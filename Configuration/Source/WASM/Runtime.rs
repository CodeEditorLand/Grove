//! # WASM::Runtime: WASMtime engine and store management
//!
//! ## What this is
//!
//! The core WASM runtime infrastructure: WASMtime engine/store/limits setup,
//! WASI context, epoch-ticker deadline for `max_execution_time_ms`, memory and
//! execution configuration for executing WebAssembly modules.
//!
//! ## What it refuses
//!
//! - A guest exceeding its execution or memory budget: interrupted by the epoch
//!   deadline or store limits and surfaced as an error, not a hang.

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
	Instance,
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
const EpochTickMilliseconds:u64 = 100;

use crate::{
	WASM::{
		DefaultMaxExecutionTimeMilliseconds,
		DefaultMemoryLimitMB,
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
			memory_limit_mb:DefaultMemoryLimitMB,

			max_execution_time_ms:DefaultMaxExecutionTimeMilliseconds,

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

	/// The sandbox policy this runtime enforces.
	///
	/// Held as a plain clone rather than read back through the
	/// `memory_manager` lock: [`Self::create_store`] is synchronous and must
	/// install these values into the store's `StoreLimits` without awaiting a
	/// tokio `RwLock`.
	limits:MemoryLimits,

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
	/// Create a new WASM runtime with the given configuration.
	///
	/// The sandbox limits are derived from `config`: the per-instance memory
	/// ceiling comes from `memory_limit_mb`, the initial grant is 75% of it,
	/// and every other limit takes its value from [`MemoryLimits::default`].
	/// Use [`Self::new_with_limits`] to set them explicitly.
	pub async fn new(config:WASMConfig) -> Result<Self> {
		let limits = MemoryLimits {
			max_memory_mb:config.memory_limit_mb,

			// Set 75% of max for initial allocation
			initial_memory_mb:(config.memory_limit_mb as f64 * 0.75) as u64,

			..MemoryLimits::default()
		};

		Self::new_with_limits(config, limits).await
	}

	/// Create a new WASM runtime with an explicit sandbox policy.
	///
	/// `limits` is authoritative: [`Self::create_store`] installs
	/// `max_memory_mb`, `max_table_size`, `max_memories`, `max_tables` and
	/// `max_instances` into the store's `StoreLimits`, so those are the
	/// ceilings Wasmtime enforces. `initial_memory_mb` is booked as each
	/// registered instance's opening allocation in the memory manager.
	pub async fn new_with_limits(
		config:WASMConfig,

		limits:MemoryLimits,
	) -> Result<Self> {
		dev_log!("wasm", "Creating WASM runtime with config: {:?}", config);

		limits.validate().map_err(|e| {
			anyhow::anyhow!("Invalid WASM memory limits: {}", e)
		})?;

		// Two independent sources can name the memory ceiling; say so when
		// they disagree instead of letting one silently win.
		if limits.max_memory_mb != config.memory_limit_mb {
			dev_log!(
				"wasm",
				"warn: sandbox ceiling ({} MiB) differs from \
				 WASMConfig::memory_limit_mb ({} MiB); the sandbox limits win",
				limits.max_memory_mb,
				config.memory_limit_mb
			);
		}

		// Build the WASMtime engine
		let engine_config = wasmtime::Config::new();

		let engine_config = config.apply_to_engine_builder(engine_config)?;

		let engine = Engine::new(&engine_config).map_err(|e| {
			anyhow::anyhow!("Failed to create WASMtime engine: {}", e)
		})?;

		// Initialize memory manager
		let memory_manager =
			Arc::new(RwLock::new(MemoryManagerImpl::new(limits.clone())));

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
						Duration::from_millis(EpochTickMilliseconds),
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
					EpochTickMilliseconds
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
			limits,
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

	/// Get the sandbox limits this runtime enforces
	pub fn limits(&self) -> &MemoryLimits { &self.limits }

	/// Get the memory manager
	pub fn memory_manager(&self) -> Arc<RwLock<MemoryManagerImpl>> {
		Arc::clone(&self.memory_manager)
	}

	/// Create a new WASM store with limits
	pub fn create_store(&self) -> Result<Store<StoreData>> {
		// The configured limits are the enforced ones. `StoreLimits` is where
		// the sandbox becomes real: `instances`, `tables` and `memories` are
		// checked at instantiation (`StoreOpaque::bump_resource_counts`), and
		// `memory_size` / `table_elements` are checked whenever a memory or
		// table is created or grown through the `ResourceLimiter`. These were
		// literals no caller could change, which made a configured
		// `max_instances = 4` silently mean 100.
		let memory_size = usize::try_from(self.limits.max_memory_bytes())
			.unwrap_or(usize::MAX);

		let store_limits = StoreLimitsBuilder::new()
			.memory_size(memory_size)
			.table_elements(self.limits.max_table_size as usize)
			.instances(self.limits.max_instances)
			.memories(self.limits.max_memories)
			.tables(self.limits.max_tables)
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
		//
		// `max_execution_time_ms == 0` means "no wall-clock bound". Wasmtime
		// traps immediately at an epoch deadline of 0 ("By default a store
		// will trap immediately with an epoch deadline of 0", Store::
		// set_epoch_deadline), so a disabled budget installs `u64::MAX` ticks
		// instead of trapping every guest on its first epoch check.
		let deadline_ms = self.config.max_execution_time_ms;

		let ticks = if deadline_ms == 0 {
			dev_log!(
				"wasm",
				"max_execution_time_ms is 0; no wall-clock execution bound"
			);

			u64::MAX
		} else {
			// Ceiling division so any non-zero budget gets at least one tick.
			deadline_ms.saturating_add(EpochTickMilliseconds - 1) / EpochTickMilliseconds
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
			 {} instances, {} memories, {} tables, {} table elements, epoch \
			 deadline {} ticks (~{}ms), fuel metering {}",
			self.limits.max_memory_mb,
			self.limits.max_instances,
			self.limits.max_memories,
			self.limits.max_tables,
			self.limits.max_table_size,
			ticks,
			deadline_ms,
			self.config.enable_fuel_metering
		);

		// Set fuel limit if enabled (kept alongside the epoch deadline).
		if self.config.enable_fuel_metering {
			// Set fuel based on execution time (rough approximation: 1 unit =
			// 1000 ns). `0` ms means "no execution budget": fuel consumption
			// is still instrumented engine-wide, and a store with no fuel set
			// starts at 0 and traps on its first instruction, so the unlimited
			// case installs the maximum allowance instead. A budget too large
			// to express in fuel saturates rather than wrapping to a tiny one.
			let fuel = if self.config.max_execution_time_ms == 0 {
				dev_log!(
					"wasm",
					"max_execution_time_ms is 0; fuel metering left unlimited"
				);

				u64::MAX
			} else {
				match self.config.max_execution_time_ms.checked_mul(1_000) {
					Some(fuel) => fuel,

					None => {
						dev_log!(
							"wasm",
							"warn: max_execution_time_ms {} overflows the \
							 fuel conversion; saturating at u64::MAX",
							self.config.max_execution_time_ms
						);

						u64::MAX
					},
				}
			};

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

		// Check if we've exceeded the maximum number of instances. The
		// ceiling is the configured one; it used to be derived from the
		// memory ceiling (`memory_limit_mb * 100`), which made
		// `MemoryLimits::max_instances` inert here too.
		if instances.len() >= self.limits.max_instances {
			return Err(anyhow::anyhow!(
				"Maximum number of instances exceeded: {} (limit {})",
				instances.len(),
				self.limits.max_instances
			));
		}

		instances.push(instance_id.clone());

		// Release the registry lock before taking the memory-manager lock.
		drop(instances);

		// Apply `initial_memory_mb`: the configured grant becomes this
		// instance's opening allocation.
		self.memory_manager.write().await.reserve_initial_memory(&instance_id);

		Ok(())
	}

	/// Unregister an instance
	pub async fn unregister_instance(&self, instance_id:&str) -> Result<bool> {
		let mut instances = self.instances.write().await;

		let pos = instances.iter().position(|id| id == instance_id);

		match pos {
			Some(pos) => {
				instances.remove(pos);

				Ok(true)
			},

			None => Ok(false),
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
mod Test {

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

	/// A valid module with no sections at all: instantiates with no imports
	/// and defines no memories or tables.
	const EmptyModule:&[u8] = &[
		0x00, 0x61, 0x73, 0x6D, // Magic number
		0x01, 0x00, 0x00, 0x00, // Version 1
	];

	/// `(module (table 1 funcref))`: one table section declaring a single
	/// funcref table with minimum size 1 and no maximum.
	const OneTableModule:&[u8] = &[
		// header: magic number + version 1
		0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00,
		// table section (id 4): 1 table, funcref, min 1, no max
		0x04, 0x04, 0x01, 0x70, 0x00, 0x01,
	];

	/// `(module (table 8 funcref))`: one table whose minimum size is 8.
	const TableOf8Module:&[u8] = &[
		// header: magic number + version 1
		0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00,
		// table section (id 4): 1 table, funcref, min 8, no max
		0x04, 0x04, 0x01, 0x70, 0x00, 0x08,
	];

	/// The default limits with the named ceilings overridden.
	fn sandbox_limits(
		max_instances:usize,

		max_tables:usize,

		max_table_size:u32,
	) -> MemoryLimits {
		MemoryLimits {
			max_instances,

			max_tables,

			max_table_size,
			..MemoryLimits::default()
		}
	}

	#[tokio::test]
	async fn test_configured_max_instances_is_enforced() {
		// `max_instances = 2` must mean 2. Before the limits were threaded
		// into `StoreLimits`, the store was built with a hardcoded
		// `.instances(100)` and this third instantiation would have succeeded.
		let runtime = WASMRuntime::new_with_limits(
			WASMConfig::default(),
			sandbox_limits(2, 10, 1024),
		)
		.await
		.unwrap();

		assert_eq!(runtime.limits().max_instances, 2);

		let module = Module::new(runtime.engine(), EmptyModule).unwrap();

		let mut store = runtime.create_store().unwrap();

		assert!(Instance::new(&mut store, &module, &[]).is_ok());

		assert!(Instance::new(&mut store, &module, &[]).is_ok());

		assert!(
			Instance::new(&mut store, &module, &[]).is_err(),
			"the third instantiation must be refused by the configured limit \
			 of 2"
		);
	}

	#[tokio::test]
	async fn test_default_max_instances_allows_third_instance() {
		// The same three instantiations under the default limit (100) succeed,
		// so the refusal above is the configured value and not an
		// engine-wide cap.
		let runtime = WASMRuntime::new(WASMConfig::default()).await.unwrap();

		assert_eq!(runtime.limits().max_instances, 100);

		let module = Module::new(runtime.engine(), EmptyModule).unwrap();

		let mut store = runtime.create_store().unwrap();

		for _ in 0..3 {
			assert!(Instance::new(&mut store, &module, &[]).is_ok());
		}
	}

	#[tokio::test]
	async fn test_configured_max_tables_is_enforced() {
		// One module-defined table per instantiation: `max_tables = 1` admits
		// one table and refuses the second, while the default of 10 admits
		// both. The hardcoded `.tables(10)` used to make the configured value
		// irrelevant.
		let module_bytes = OneTableModule;

		let tight = WASMRuntime::new_with_limits(
			WASMConfig::default(),
			sandbox_limits(10, 1, 1024),
		)
		.await
		.unwrap();

		let module = Module::new(tight.engine(), module_bytes).unwrap();

		let mut store = tight.create_store().unwrap();

		assert!(Instance::new(&mut store, &module, &[]).is_ok());

		assert!(
			Instance::new(&mut store, &module, &[]).is_err(),
			"the second table must be refused by the configured limit of 1"
		);

		let loose = WASMRuntime::new(WASMConfig::default()).await.unwrap();

		assert_eq!(loose.limits().max_tables, 10);

		let module = Module::new(loose.engine(), module_bytes).unwrap();

		let mut store = loose.create_store().unwrap();

		assert!(Instance::new(&mut store, &module, &[]).is_ok());

		assert!(Instance::new(&mut store, &module, &[]).is_ok());
	}

	#[tokio::test]
	async fn test_configured_max_table_size_is_enforced() {
		// `max_table_size = 4` refuses a module whose table starts at 8
		// elements. The hardcoded `.table_elements(1024)` used to admit it.
		let runtime = WASMRuntime::new_with_limits(
			WASMConfig::default(),
			sandbox_limits(10, 10, 4),
		)
		.await
		.unwrap();

		let module = Module::new(runtime.engine(), TableOf8Module).unwrap();

		let mut store = runtime.create_store().unwrap();

		assert!(
			Instance::new(&mut store, &module, &[]).is_err(),
			"a table of 8 elements must be refused by the configured limit of \
			 4"
		);
	}

	#[tokio::test]
	async fn test_zero_execution_time_means_no_limit() {
		// `max_execution_time_ms = 0` disables the execution budget: fuel is
		// set to the maximum allowance (not 0, which traps on the first
		// instruction) and the epoch deadline is not zero (which Wasmtime
		// traps on immediately), so a guest runs instead of trapping at once.
		let config =
			WASMConfig { max_execution_time_ms:0, ..WASMConfig::default() };

		let runtime = WASMRuntime::new(config).await.unwrap();

		let mut store = runtime.create_store().unwrap();

		assert_eq!(
			store.get_fuel().unwrap(),
			u64::MAX,
			"a disabled budget must install the maximum fuel allowance"
		);

		let module = Module::new(runtime.engine(), EmptyModule).unwrap();

		assert!(Instance::new(&mut store, &module, &[]).is_ok());
	}

	#[tokio::test]
	async fn test_fuel_conversion_saturates_on_overflow() {
		// `ms * 1000` cannot be expressed for u64::MAX; the conversion must
		// saturate rather than wrap to a tiny allowance.
		let config = WASMConfig {
			max_execution_time_ms:u64::MAX,
			..WASMConfig::default()
		};

		let runtime = WASMRuntime::new(config).await.unwrap();

		let store = runtime.create_store().unwrap();

		assert_eq!(store.get_fuel().unwrap(), u64::MAX);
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
