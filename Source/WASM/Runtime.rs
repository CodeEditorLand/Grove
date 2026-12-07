//! WASM Runtime Module
//!
//! Provides WASMtime engine and store management for executing WebAssembly
//! modules. This module handles the core WASM runtime infrastructure.

use std::{
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
	time::Duration,
};

use anyhow::Result;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use wasmtime::{
	Engine,
	Linker,
	Module,
	Store,
	StoreLimits,
	StoreLimitsBuilder,
	WasmBacktraceDetails,
};
use wasmtime_wasi::{
	WasiCtxBuilder,
	p1::{self, WasiP1Ctx},
};

/// Wall-clock granularity, in milliseconds, of the epoch ticker that drives
/// Wasmtime's epoch-interruption deadline. The configured
/// `max_execution_time_ms` is converted into a count of these ticks. This is a
/// mechanism parameter (the resolution of the bound), not a limit default.
const EPOCH_TICK_MS:u64 = 100;

use crate::{
	WASM::{
		DEFAULT_MAX_EXECUTION_TIME_MS,
		DEFAULT_MEMORY_LIMIT_MB,
		MemoryManager::{MemoryLimits, MemoryManagerImpl},
	},
	dev_log,
};

/// Configuration for the WASM runtime
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WASMConfig {
	/// Memory limit in MB for WASM modules
	pub memory_limit_mb:u64,

	/// Maximum execution time in milliseconds
	pub max_execution_time_ms:u64,

	/// Enable WASI (WebAssembly System Interface)
	pub enable_wasi:bool,

	/// Enable debugging support
	pub enable_debug:bool,

	/// Allow WASM modules to spawn threads
	pub allow_threads:bool,

	/// Allow WASM modules to access host memory
	pub allow_host_memory:bool,

	/// Enable fuel metering for execution limits
	pub enable_fuel_metering:bool,
}

impl Default for WASMConfig {
	fn default() -> Self {
		Self {
			memory_limit_mb:DEFAULT_MEMORY_LIMIT_MB,

			max_execution_time_ms:DEFAULT_MAX_EXECUTION_TIME_MS,

			enable_wasi:true,

			enable_debug:cfg!(debug_assertions),

			allow_threads:false,

			allow_host_memory:false,

			enable_fuel_metering:true,
		}
	}
}

impl WASMConfig {
	/// Create a new WASM configuration with custom settings
	pub fn new(
		memory_limit_mb:u64,

		max_execution_time_ms:u64,

		enable_wasi:bool,
	) -> Self {
		Self {
			memory_limit_mb,

			max_execution_time_ms,

			enable_wasi,
			..Default::default()
		}
	}

	/// Apply this configuration to a WASMtime engine builder
	fn apply_to_engine_builder(
		&self,

		mut builder:wasmtime::Config,
	) -> Result<wasmtime::Config> {
		// Enable WASM
		builder.wasm_component_model(false);

		// WASI has no engine-level switch: `wasi_snapshot_preview1` imports
		// resolve only when the linker carries them, so the flag is honoured
		// in `create_linker` through
		// `wasmtime_wasi::p1::add_to_linker_sync`. Logging it here keeps the
		// engine-side view of the configuration honest.
		if self.enable_wasi {
			dev_log!(
				"wasm",
				"[WASMRuntime] WASI support enabled, imports added in \
				 create_linker"
			);
		}

		// Enable fuel metering for execution limits
		if self.enable_fuel_metering {
			builder.consume_fuel(true);
		}

		// Enable epoch interruption so a wall-clock deadline can trap a guest
		// that blocks inside a host import (fuel only bounds executed
		// instructions and cannot interrupt a blocked host call).
		builder.epoch_interruption(true);

		// Enable multi-memory if needed
		builder.wasm_multi_memory(false);

		// Enable multi-threading if allowed
		builder.wasm_threads(self.allow_threads);

		// Enable reference types
		builder.wasm_reference_types(true);

		// Enable SIMD if available
		builder.wasm_simd(true);

		// Enable bulk memory operations
		builder.wasm_bulk_memory(true);

		// Enable debugging in debug builds
		if self.enable_debug {
			builder.debug_info(true);

			builder.wasm_backtrace_details(WasmBacktraceDetails::Enable);
		}

		Ok(builder)
	}
}

/// Store-local state for a single guest instance.
///
/// A `Store<T>` carries exactly one `T`, and two pieces of state have to reach
/// it: the resource limiter Wasmtime enforces through `Store::limiter`, and the
/// WASI context that the `wasi_snapshot_preview1` host functions project from.
/// They live in one value: `limits` is the limiter projection target, `wasi` is
/// the WASI one.
pub struct StoreData {
	/// Enforced memory, table and instance ceilings for this store.
	pub limits:StoreLimits,

	/// WASI preview1 context for this store.
	///
	/// Built from an empty [`WasiCtxBuilder`]: no inherited stdio, no
	/// preopened directories, no environment, no sockets. Every WASI
	/// capability is therefore denied until a caller grants one explicitly.
	/// The context exists even when `enable_wasi` is off; the flag only
	/// decides whether the linker exposes the imports that would reach it.
	pub wasi:WasiP1Ctx,
}

/// WASM Runtime - manages WASMtime engine and stores
#[derive(Clone)]
pub struct WASMRuntime {
	engine:Engine,

	config:WASMConfig,

	memory_manager:Arc<RwLock<MemoryManagerImpl>>,

	instances:Arc<RwLock<Vec<String>>>,

	/// Shared stop flag set by `shutdown()` so the epoch ticker exits promptly
	/// instead of lingering until the runtime is dropped.
	epoch_ticker_stop:Arc<AtomicBool>,

	/// Keepalive held only by this runtime. The ticker holds a `Weak` to it,
	/// so the ticker's lifetime ends together with the last handle to this
	/// runtime (and therefore with the engine it drives).
	ticker_keepalive:Arc<()>,
}

impl WASMRuntime {
	/// Create a new WASM runtime with the given configuration
	pub async fn new(config:WASMConfig) -> Result<Self> {
		dev_log!("wasm", "Creating WASM runtime with config: {:?}", config);

		// Build the WASMtime engine
		let engine_config = wasmtime::Config::new();

		let engine_config = config.apply_to_engine_builder(engine_config)?;

		let engine = Engine::new(&engine_config).map_err(|e| {
			anyhow::anyhow!("Failed to create WASMtime engine: {}", e)
		})?;

		// Initialize memory manager
		let memory_limits = MemoryLimits {
			max_memory_mb:config.memory_limit_mb,

			// Set 75% of max for initial allocation
			initial_memory_mb:(config.memory_limit_mb as f64 * 0.75) as u64,

			max_table_size:1024,

			// Set maximum of 100 instances
			max_instances:100,

			max_memories:10,

			max_tables:10,
		};

		let memory_manager =
			Arc::new(RwLock::new(MemoryManagerImpl::new(memory_limits)));

		let epoch_ticker_stop = Arc::new(AtomicBool::new(false));

		let ticker_keepalive = Arc::new(());

		// Drive Wasmtime's epoch counter on a wall-clock ticker so that the
		// per-store epoch deadline installed in `create_store` is actually
		// reached. The task holds only a `Weak` keepalive and a stop flag, so
		// it exits when the last runtime handle drops or `shutdown()` is
		// called; its lifetime is therefore tied to the engine it drives.
		match tokio::runtime::Handle::try_current() {
			Ok(handle) => {
				let tick_engine = engine.clone();

				let tick_stop = Arc::clone(&epoch_ticker_stop);

				let tick_keepalive = Arc::downgrade(&ticker_keepalive);

				let _ = handle.spawn(async move {
					let mut ticker = tokio::time::interval(
						Duration::from_millis(EPOCH_TICK_MS),
					);

					// `interval` fires immediately once; consume that tick so
					// the epoch only advances with real elapsed time.
					ticker.tick().await;

					loop {
						ticker.tick().await;

						if tick_stop.load(Ordering::Relaxed)
							|| tick_keepalive.upgrade().is_none()
						{
							dev_log!("wasm", "epoch ticker stopping");

							break;
						}

						tick_engine.increment_epoch();
					}
				});

				dev_log!(
					"wasm",
					"epoch ticker started ({}ms ticks)",
					EPOCH_TICK_MS
				);
			},

			Err(e) => {
				// No reactor to drive the ticker: degrade gracefully. Fuel
				// metering still bounds executed instructions.
				dev_log!(
					"wasm",
					"warn: no tokio runtime available for epoch ticker ({}); \
					 wall-clock bound falls back to fuel only",
					e
				);
			},
		}

		dev_log!("wasm", "WASM runtime created successfully");

		Ok(Self {
			engine,
			config,
			memory_manager,
			instances:Arc::new(RwLock::new(Vec::new())),
			epoch_ticker_stop,
			ticker_keepalive,
		})
	}

	/// Get a reference to the WASMtime engine
	pub fn engine(&self) -> &Engine { &self.engine }

	/// Get the runtime configuration
	pub fn config(&self) -> &WASMConfig { &self.config }

	/// Get the memory manager
	pub fn memory_manager(&self) -> Arc<RwLock<MemoryManagerImpl>> {
		Arc::clone(&self.memory_manager)
	}

	/// Create a new WASM store with limits
	pub fn create_store(&self) -> Result<Store<StoreData>> {
		let store_limits = StoreLimitsBuilder::new()
			.memory_size((self.config.memory_limit_mb * 1024 * 1024) as usize) // Convert MB to bytes
			.table_elements(1024)
			.instances(100)
			.memories(10)
			.tables(10)
			.build();

		// The limiter and the WASI context share one store data value, so this
		// is the single place that builds both: a store never exists without
		// its limiter installed, and never without the WASI context its linker
		// imports project from.
		let data = StoreData {
			limits:store_limits,

			wasi:WasiCtxBuilder::new().build_p1(),
		};

		let mut store = Store::new(&self.engine, data);

		// Install the ResourceLimiter accessor. `StoreData::limits` implements
		// `ResourceLimiter`, but Wasmtime only enforces the configured
		// memory/table/instance ceilings once this is called.
		store.limiter(|data:&mut StoreData| &mut data.limits);

		// Install a wall-clock epoch deadline derived from the existing
		// configured execution budget. `epoch_interruption` is enabled on the
		// engine and the ticker in `new()` advances the epoch, so a guest that
		// runs past this budget traps - including one blocked in a host import.
		let deadline_ms = self.config.max_execution_time_ms;

		let ticks = if deadline_ms == 0 {
			dev_log!(
				"wasm",
				"warn: max_execution_time_ms is 0; epoch deadline set to 0 \
				 ticks (guest will trap immediately)"
			);

			0u64
		} else {
			// Ceiling division so any non-zero budget gets at least one tick.
			deadline_ms.saturating_add(EPOCH_TICK_MS - 1) / EPOCH_TICK_MS
		};

		store.set_epoch_deadline(ticks);

		// The activation call is synchronous, so it cannot yield: expiry must
		// terminate with a trap. Log a clear warning at the moment of expiry
		// and return an error, which Wasmtime turns into that trap (no panic,
		// no hang). This is the synchronous-trap behaviour of
		// `epoch_deadline_trap` with an explicit warning attached.
		store.epoch_deadline_callback(|_ctx| {
			dev_log!(
				"wasm",
				"warn: WASM epoch deadline exceeded (wall-clock execution \
				 budget exhausted); trapping guest"
			);

			Err(wasmtime::Error::msg(
				"WASM epoch deadline exceeded: wall-clock execution budget \
				 exhausted",
			))
		});

		dev_log!(
			"wasm",
			"store limits installed: {}MiB memory ceiling (limiter active), \
			 epoch deadline {} ticks (~{}ms), fuel metering {}",
			self.config.memory_limit_mb,
			ticks,
			deadline_ms,
			self.config.enable_fuel_metering
		);

		// Set fuel limit if enabled (kept alongside the epoch deadline).
		if self.config.enable_fuel_metering {
			// Set fuel based on execution time (rough approximation: 1 unit =
			// 1000 ns)
			let fuel = self.config.max_execution_time_ms * 1_000; // Convert ms to fuel

			store.set_fuel(fuel).map_err(|e| {
				anyhow::anyhow!("Failed to set fuel limit: {}", e)
			})?;
		}

		Ok(store)
	}

	/// Create a linker for the runtime.
	///
	/// The linker is typed on [`StoreData`] rather than generic over `T`: the
	/// WASI imports project from the store's data through a closure from
	/// `&mut T` to `&mut WasiP1Ctx`, which only a concrete data type can
	/// provide.
	///
	/// The synchronous WASI variants are deliberate. This engine does not
	/// enable Wasmtime's async support, and activation calls guests through
	/// `Func::call` on a blocking thread, so async host functions would be the
	/// wrong side of the store's mode.
	pub fn create_linker(
		&self,

		async_support:bool,
	) -> Result<Linker<StoreData>> {
		let mut linker = Linker::new(&self.engine);

		// `enable_wasi` is observable exactly here. With the flag on, the
		// linker carries `wasi_snapshot_preview1` and a guest that imports it
		// instantiates; with the flag off, the same guest fails with "unknown
		// import" rather than silently running without the interface it asked
		// for.
		if self.config.enable_wasi {
			p1::add_to_linker_sync(&mut linker, |data:&mut StoreData| {
				&mut data.wasi
			})
			.map_err(|e| {
				anyhow::anyhow!(
					"Failed to add WASI preview1 imports to the linker: {}",
					e
				)
			})?;

			dev_log!(
				"wasm",
				"[WASMRuntime] WASI preview1 imports added to linker"
			);
		}

		// Configure async support
		if async_support {
			linker.allow_shadowing(true);
		}

		Ok(linker)
	}

	/// Compile a WASM module from bytes
	pub fn compile_module(&self, wasm_bytes:&[u8]) -> Result<Module> {
		dev_log!("wasm", "Compiling WASM module ({} bytes)", wasm_bytes.len());

		let module =
			Module::from_binary(&self.engine, wasm_bytes).map_err(|e| {
				anyhow::anyhow!("Failed to compile WASM module: {}", e)
			})?;

		dev_log!("wasm", "WASM module compiled successfully");

		Ok(module)
	}

	/// Validate a WASM module without compiling
	pub fn validate_module(&self, wasm_bytes:&[u8]) -> Result<bool> {
		dev_log!("wasm", "Validating WASM module ({} bytes)", wasm_bytes.len());

		let result = Module::validate(&self.engine, wasm_bytes);

		match result {
			Ok(()) => {
				dev_log!("wasm", "WASM module validation passed");

				Ok(true)
			},

			Err(e) => {
				dev_log!("wasm", "WASM module validation failed: {}", e);

				Ok(false)
			},
		}
	}

	/// Register an instance
	pub async fn register_instance(&self, instance_id:String) -> Result<()> {
		let mut instances = self.instances.write().await;

		// Check if we've exceeded the maximum number of instances
		if instances.len() >= self.config.memory_limit_mb as usize * 100 {
			return Err(anyhow::anyhow!(
				"Maximum number of instances exceeded: {}",
				instances.len()
			));
		}

		instances.push(instance_id);

		Ok(())
	}

	/// Unregister an instance
	pub async fn unregister_instance(&self, instance_id:&str) -> Result<bool> {
		let mut instances = self.instances.write().await;

		let pos = instances.iter().position(|id| id == instance_id);

		if let Some(pos) = pos {
			instances.remove(pos);

			Ok(true)
		} else {
			Ok(false)
		}
	}

	/// Get the number of active instances
	pub async fn instance_count(&self) -> usize {
		self.instances.read().await.len()
	}

	/// Shutdown the runtime and cleanup resources
	pub async fn shutdown(&self) -> Result<()> {
		dev_log!("wasm", "Shutting down WASM runtime");

		// End the epoch ticker's lifetime along with the engine it drives.
		self.epoch_ticker_stop.store(true, Ordering::Relaxed);

		let instance_count = self.instance_count().await;

		if instance_count > 0 {
			dev_log!(
				"wasm",
				"warn: shutting down with {} active instances",
				instance_count
			);
		}

		// Clear instances
		self.instances.write().await.clear();

		dev_log!("wasm", "WASM runtime shutdown complete");

		Ok(())
	}
}

#[cfg(test)]
mod tests {

	use super::*;

	#[tokio::test]
	async fn test_wasm_runtime_creation() {
		let runtime = WASMRuntime::new(WASMConfig::default()).await;

		assert!(runtime.is_ok());
	}

	#[tokio::test]
	async fn test_wasm_config_default() {
		let config = WASMConfig::default();

		assert!(config.enable_wasi);

		assert_eq!(config.memory_limit_mb, 512);
	}

	#[tokio::test]
	async fn test_create_store() {
		let runtime = WASMRuntime::new(WASMConfig::default()).await.unwrap();

		let store = runtime.create_store();

		assert!(store.is_ok());
	}

	#[tokio::test]
	async fn test_instance_registration() {
		let runtime = WASMRuntime::new(WASMConfig::default()).await.unwrap();

		runtime.register_instance("test-instance".to_string()).await.unwrap();

		assert_eq!(runtime.instance_count().await, 1);

		runtime.unregister_instance("test-instance").await.unwrap();

		assert_eq!(runtime.instance_count().await, 0);
	}

	#[tokio::test]
	async fn test_validate_module() {
		let runtime = WASMRuntime::new(WASMConfig::default()).await.unwrap();

		// Simple WASM module (empty)
		let empty_wasm = vec![
			0x00, 0x61, 0x73, 0x6D, // Magic number
			0x01, 0x00, 0x00, 0x00, // Version 1
		];

		// This will fail validation because it's incomplete, but tests the
		// method
		let result = runtime.validate_module(&empty_wasm);

		// We don't assert on the result since it depends on WASMtime
		// implementation
	}
}

impl std::fmt::Debug for WASMRuntime {
	fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "WASMRuntime")
	}
}
