//! # WASM::Runtime: WASMtime engine and store management
//!
//! ## Contract
//!
//! - `WASMConfig`: memory limit, max execution time, WASI, debug, threads,
//!   host-memory and fuel flags; `Default` uses `DefaultMemoryLimitMB`,
//!   `DefaultMaxExecutionTimeMilliseconds`, WASI on, fuel on, threads and host
//!   memory off, debug from `cfg!(debug_assertions)`.
//! - `WasiCapabilities`: the deny-by-default WASI preview1 grants; preopened
//!   directories, environment variables, arguments, stdio inheritance, host
//!   env/args inheritance and network access are all off/empty by default.
//!   `GrantWasiDir`, `GrantWasiEnv`, `GrantWasiArg`, `InheritWasiEnv`,
//!   `InheritWasiArgs`, `InheritWasiStdio` and `AllowWasiNetwork` add grants.
//! - `WASMConfig::lazy_compilation` is advisory (wasmtime 52 has no lazy
//!   compilation); `optimized` selects `OptLevel::Speed` or `OptLevel::None`;
//!   `enable_cache`/`cache_dir` install wasmtime's engine-wide compilation
//!   cache.
//! - `WASMRuntime::new(config) -> Result<Self>`: derives limits (initial 75% of
//!   `memory_limit_mb`, other fields from `MemoryLimits::default`) and
//!   delegates to `NewWithLimits`; `NewWithLimits(config, limits) ->
//!   Result<Self>` refuses invalid limits via `limits.validate()` (mechanism:
//!   `Result`) and logs a warning when `limits.max_memory_mb` differs from
//!   `config.memory_limit_mb` (the sandbox limits win).
//! - `MUST` spawn an epoch ticker at `EpochTickMilliseconds` (100 ms) on the
//!   current tokio runtime when one exists; without a runtime it degrades to
//!   fuel-only with a warning.
//! - `CreateStore() -> Result<Store<StoreData>>`: installs `StoreLimits` from
//!   `limits`, sets the epoch deadline (`max_execution_time_ms == 0` means
//!   `u64::MAX` ticks, otherwise ceiling-divided ticks) and sets fuel when
//!   enabled (`0` ms means `u64::MAX`, otherwise `ms * 1000` saturating).
//!   Builds the WASI preview1 context from `config.wasi_capabilities`; a
//!   preopened directory that cannot be opened refuses the store (mechanism:
//!   `Result`).
//! - `CreateLinker(async_support) -> Result<Linker<StoreData>>`: adds WASI
//!   preview1 sync imports when `enable_wasi`, enables shadowing when
//!   `async_support` is true.
//! - `CompileModule` refuses uncompilable bytes (mechanism: `Result`);
//!   `ValidateModule` returns `Ok(false)` for an invalid module;
//!   `RegisterInstance` refuses at `max_instances` (mechanism: `Result`) and
//!   books the initial allocation; `UnregisterInstance` returns `Ok(false)`
//!   when absent and releases the instance's memory-manager allocations;
//!   `shutdown` sets the ticker stop flag and clears instances.
//!
//! ## Limits
//!
//! - `async_support` selects `p1::add_to_linker_async` (and enables
//!   `allow_shadowing`) when true and `p1::add_to_linker_sync` when false.
//! - `ValidateModule` logs the validation error and returns `Ok(false)`; the
//!   error is not propagated.
//! - `shutdown` signals the ticker, releases each registered instance's
//!   memory-manager allocations (`DeallocateAllForInstance`) and empties the
//!   instance registry; it cannot drop the shared `Engine` (held by clones) and
//!   does not await in-flight guest calls.
//! - `EpochTickMilliseconds` bounds epoch granularity to 100 ms.

use std::{
	path::PathBuf,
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
	Cache,
	CacheConfig,
	Engine,
	Instance,
	Linker,
	Module,
	OptLevel,
	Store,
	StoreLimits,
	StoreLimitsBuilder,
	WasmBacktraceDetails,
};
use wasmtime_wasi::{
	FsPerms,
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

/// One host directory granted to WASI guests.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WasiPreopenDir {
	/// Host directory that is preopened.
	pub host_path:PathBuf,

	/// Guest-visible path the host directory is mounted at.
	pub guest_path:String,

	/// Whether the guest may write under the preopened directory.
	pub read_write:bool,
}

/// WASI preview1 capability grants for one runtime.
///
/// Every field is denied or empty by default: a guest gets no directories, no
/// environment, no arguments, no inherited stdio and no network unless the
/// host grants it here.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WasiCapabilities {
	/// Host directories mounted into the guest filesystem.
	pub preopened_dirs:Vec<WasiPreopenDir>,

	/// Environment variables granted to the guest.
	pub env:Vec<(String, String)>,

	/// Arguments granted to the guest.
	pub args:Vec<String>,

	/// Inherit the host process environment.
	pub inherit_env:bool,

	/// Inherit the host process arguments.
	pub inherit_args:bool,

	/// Inherit host stdin/stdout/stderr.
	pub inherit_stdio:bool,

	/// Allow WASI sockets (TCP, UDP and IP name lookup).
	pub allow_network:bool,
}

/// Configuration for the WASM runtime
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

	/// WASI preview1 capability grants; denied by default.
	pub wasi_capabilities:WasiCapabilities,

	/// Request lazy compilation (advisory: wasmtime 52 compiles eagerly).
	pub lazy_compilation:bool,

	/// Enable the engine-wide wasmtime compilation cache.
	pub enable_cache:bool,

	/// Directory for the wasmtime compilation cache. A relative path is
	/// resolved against the process working directory.
	pub cache_dir:Option<PathBuf>,

	/// Optimize compiled code; `false` compiles at `OptLevel::None`.
	pub optimized:bool,
}

impl Default for WASMConfig {
	fn default() -> Self {
		Self {
			allow_host_memory:false,

			allow_threads:false,

			cache_dir:None,

			enable_debug:cfg!(debug_assertions),

			enable_cache:false,

			enable_fuel_metering:true,

			enable_wasi:true,

			lazy_compilation:false,

			max_execution_time_ms:DefaultMaxExecutionTimeMilliseconds,

			memory_limit_mb:DefaultMemoryLimitMB,

			optimized:true,

			wasi_capabilities:WasiCapabilities::default(),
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
			enable_wasi,

			max_execution_time_ms,

			memory_limit_mb,
			..Default::default()
		}
	}

	/// Grant one host directory to WASI guests.
	pub fn GrantWasiDir(
		&mut self,

		host_path:impl Into<PathBuf>,

		guest_path:impl Into<String>,

		read_write:bool,
	) -> &mut Self {
		self.wasi_capabilities.preopened_dirs.push(WasiPreopenDir {
			guest_path:guest_path.into(),

			host_path:host_path.into(),

			read_write,
		});

		self
	}

	/// Grant one environment variable to WASI guests.
	pub fn GrantWasiEnv(
		&mut self,

		key:impl Into<String>,

		value:impl Into<String>,
	) -> &mut Self {
		self.wasi_capabilities.env.push((key.into(), value.into()));

		self
	}

	/// Grant one argument to WASI guests.
	pub fn GrantWasiArg(&mut self, arg:impl Into<String>) -> &mut Self {
		self.wasi_capabilities.args.push(arg.into());

		self
	}

	/// Let WASI guests inherit the host process environment.
	pub fn InheritWasiEnv(&mut self) -> &mut Self {
		self.wasi_capabilities.inherit_env = true;

		self
	}

	/// Let WASI guests inherit the host process arguments.
	pub fn InheritWasiArgs(&mut self) -> &mut Self {
		self.wasi_capabilities.inherit_args = true;

		self
	}

	/// Let WASI guests inherit host stdin/stdout/stderr.
	pub fn InheritWasiStdio(&mut self) -> &mut Self {
		self.wasi_capabilities.inherit_stdio = true;

		self
	}

	/// Allow WASI guests TCP, UDP and IP name lookup.
	pub fn AllowWasiNetwork(&mut self) -> &mut Self {
		self.wasi_capabilities.allow_network = true;

		self
	}

	/// Apply this configuration to a WASMtime engine builder
	fn ApplyToEngineBuilder(
		&self,

		mut builder:wasmtime::Config,
	) -> Result<wasmtime::Config> {
		// Disable the component model; modules are core WASM only.
		builder.wasm_component_model(false);

		// WASI has no engine-level switch: `wasi_snapshot_preview1` imports
		// resolve only when the linker carries them, so the flag is honoured
		// in `CreateLinker` through
		// `wasmtime_wasi::p1::add_to_linker_sync`. Logging it here keeps the
		// engine-side view of the configuration honest.
		if self.enable_wasi {
			dev_log!(
				"wasm",
				"[WASMRuntime] WASI support enabled, imports added in \
				 CreateLinker"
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

		// Disable multi-memory.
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

		// `optimized` is an engine-level Cranelift setting; a caller that
		// wants a different level gets a runtime built with that config (the
		// module loader selects one per `ModuleLoadOptions`).
		builder.cranelift_opt_level(match self.optimized {
			true => OptLevel::Speed,

			false => OptLevel::None,
		});

		// wasmtime 52's Config has no lazy-compilation switch: modules are
		// compiled eagerly. Say so instead of pretending the flag took effect.
		if self.lazy_compilation {
			dev_log!(
				"wasm",
				"warn: lazy_compilation requested but wasmtime 52 compiles \
				 modules eagerly; the flag is advisory"
			);
		}

		// The compilation cache is an engine-wide wasmtime facility. The cache
		// directory must be absolute; resolve a relative path against the
		// process working directory so the configuration is usable as written.
		if self.enable_cache {
			let mut cache_config = CacheConfig::new();

			if let Some(directory) = &self.cache_dir {
				let absolute = match directory.is_absolute() {
					true => directory.clone(),

					false => {
						std::env::current_dir()
							.map(|cwd| cwd.join(directory))
							.map_err(|error| {
							anyhow::anyhow!(
								"Cannot resolve cache directory {:?}: {}",
								directory,
								error
							)
						})?
					},
				};

				cache_config.with_directory(absolute);
			}

			let cache = Cache::new(cache_config).map_err(|error| {
				anyhow::anyhow!(
					"Failed to create wasmtime compilation cache: {}",
					error
				)
			})?;

			builder.cache(Some(cache));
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
	/// Built from [`WASMConfig::wasi_capabilities`]: by default no inherited
	/// stdio, no preopened directories, no environment, no arguments and no
	/// sockets, so every WASI capability is denied until a caller grants one
	/// explicitly. The context exists even when `enable_wasi` is off; the
	/// flag only decides whether the linker exposes the imports that would
	/// reach it.
	pub wasi:WasiP1Ctx,
}

/// WASM Runtime - manages WASMtime engine and stores
#[derive(Clone)]
pub struct WASMRuntime {
	/// WASMtime engine driving compilation and stores.
	engine:Engine,

	/// Configuration used to build the engine and stores.
	config:WASMConfig,

	/// The sandbox policy this runtime enforces.
	///
	/// Held as a plain clone rather than read back through the
	/// `memory_manager` lock: [`Self::CreateStore`] is synchronous and must
	/// install these values into the store's `StoreLimits` without awaiting a
	/// tokio `RwLock`.
	limits:MemoryLimits,

	/// Memory manager shared with transports and callers.
	memory_manager:Arc<RwLock<MemoryManagerImpl>>,

	/// Registered instance ids.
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
	/// Use [`Self::NewWithLimits`] to set them explicitly.
	///
	/// # Errors
	///
	/// Returns an error when the derived limits are invalid or the engine
	/// cannot be created.
	pub async fn new(config:WASMConfig) -> Result<Self> {
		let limits = MemoryLimits {
			// Set 75% of max for initial allocation
			initial_memory_mb:(config.memory_limit_mb as f64 * 0.75) as u64,

			max_memory_mb:config.memory_limit_mb,

			..MemoryLimits::default()
		};

		Self::NewWithLimits(config, limits).await
	}

	/// Create a new WASM runtime with an explicit sandbox policy.
	///
	/// `limits` is authoritative: [`Self::CreateStore`] installs
	/// `max_memory_mb`, `max_table_size`, `max_memories`, `max_tables` and
	/// `max_instances` into the store's `StoreLimits`, so those are the
	/// ceilings Wasmtime enforces. `initial_memory_mb` is booked as each
	/// registered instance's opening allocation in the memory manager.
	///
	/// # Errors
	///
	/// Returns an error when `limits.validate()` fails or the engine cannot be
	/// created.
	pub async fn NewWithLimits(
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

		let engine_config = config.ApplyToEngineBuilder(engine_config)?;

		let engine = Engine::new(&engine_config).map_err(|e| {
			anyhow::anyhow!("Failed to create WASMtime engine: {}", e)
		})?;

		// Initialize memory manager
		let memory_manager =
			Arc::new(RwLock::new(MemoryManagerImpl::new(limits.clone())));

		let epoch_ticker_stop = Arc::new(AtomicBool::new(false));

		let ticker_keepalive = Arc::new(());

		// Drive Wasmtime's epoch counter on a wall-clock ticker so that the
		// per-store epoch deadline installed in `CreateStore` is actually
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
			config,
			engine,
			epoch_ticker_stop,
			instances:Arc::new(RwLock::new(Vec::new())),
			limits,
			memory_manager,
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
	pub fn MemoryManager(&self) -> Arc<RwLock<MemoryManagerImpl>> {
		Arc::clone(&self.memory_manager)
	}

	/// Create a new WASM store with limits
	///
	/// # Errors
	///
	/// Returns an error when a configured WASI preopened directory cannot be
	/// opened or the fuel limit cannot be set.
	pub fn CreateStore(&self) -> Result<Store<StoreData>> {
		// The configured limits are the enforced ones. `StoreLimits` is where
		// the sandbox becomes real: `instances`, `tables` and `memories` are
		// checked at instantiation (`StoreOpaque::bump_resource_counts`), and
		// `memory_size` / `table_elements` are checked whenever a memory or
		// table is created or grown through the `ResourceLimiter`.
		let memory_size =
			usize::try_from(self.limits.MaxMemoryBytes()).unwrap_or(usize::MAX);

		// The limiter and the WASI context share one store data value, so this
		// is the single place that builds both: a store never exists without
		// its limiter installed, and never without the WASI context its linker
		// imports project from.
		let capabilities = &self.config.wasi_capabilities;

		let mut wasi_builder = WasiCtxBuilder::new();

		if capabilities.inherit_stdio {
			wasi_builder.inherit_stdio();
		}

		if capabilities.inherit_env {
			wasi_builder.inherit_env();
		}

		if !capabilities.env.is_empty() {
			wasi_builder.envs(capabilities.env.as_slice());
		}

		if capabilities.inherit_args {
			wasi_builder.inherit_args();
		}

		if !capabilities.args.is_empty() {
			wasi_builder.args(capabilities.args.as_slice());
		}

		if capabilities.allow_network {
			wasi_builder.inherit_network();

			wasi_builder.allow_tcp(true);

			wasi_builder.allow_udp(true);

			wasi_builder.allow_ip_name_lookup(true);
		}

		for directory in &capabilities.preopened_dirs {
			let permissions = match directory.read_write {
				true => FsPerms::ReadWrite,

				false => FsPerms::ReadOnly,
			};

			wasi_builder
				.preopened_dir(
					&directory.host_path,
					&directory.guest_path,
					permissions,
				)
				.map_err(|error| {
					anyhow::anyhow!(
						"Failed to preopen WASI directory {:?} at {:?}: {}",
						directory.host_path,
						directory.guest_path,
						error
					)
				})?;
		}

		let data = StoreData {
			limits:StoreLimitsBuilder::new()
				.memory_size(memory_size)
				.table_elements(self.limits.max_table_size as usize)
				.instances(self.limits.max_instances)
				.memories(self.limits.max_memories)
				.tables(self.limits.max_tables)
				.build(),

			wasi:wasi_builder.build_p1(),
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
			deadline_ms.saturating_add(EpochTickMilliseconds - 1)
				/ EpochTickMilliseconds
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
				G!(Take_Some_Or(
					self.config.max_execution_time_ms.checked_mul(1_000),
					fuel,
					{
						dev_log!(
							"wasm",
							"warn: max_execution_time_ms {} overflows the \
							 fuel conversion; saturating at u64::MAX",
							self.config.max_execution_time_ms
						);

						u64::MAX
					}
				))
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
	///
	/// # Errors
	///
	/// Returns an error when the WASI preview1 imports cannot be added to the
	/// linker.
	pub fn CreateLinker(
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
			(match async_support {
				true => {
					p1::add_to_linker_async(
						&mut linker,
						|data:&mut StoreData| &mut data.wasi,
					)
				},

				false => {
					p1::add_to_linker_sync(
						&mut linker,
						|data:&mut StoreData| &mut data.wasi,
					)
				},
			})
			.map_err(|e| {
				anyhow::anyhow!(
					"Failed to add WASI preview1 imports to the linker: {}",
					e
				)
			})?;

			dev_log!(
				"wasm",
				"[WASMRuntime] WASI preview1 imports added to linker ({})",
				match async_support {
					true => "async",

					false => "sync",
				}
			);
		}

		// Configure async support
		if async_support {
			linker.allow_shadowing(true);
		}

		Ok(linker)
	}

	/// Compile a WASM module from bytes
	///
	/// # Errors
	///
	/// Returns an error when Wasmtime cannot compile the bytes.
	pub fn CompileModule(&self, wasm_bytes:&[u8]) -> Result<Module> {
		dev_log!("wasm", "Compiling WASM module ({} bytes)", wasm_bytes.len());

		dev_log!("wasm", "WASM module compiled successfully");

		Ok(Module::from_binary(&self.engine, wasm_bytes).map_err(|e| {
			anyhow::anyhow!("Failed to compile WASM module: {}", e)
		})?)
	}

	/// Validate a WASM module without compiling
	pub fn ValidateModule(&self, wasm_bytes:&[u8]) -> Result<bool> {
		dev_log!("wasm", "Validating WASM module ({} bytes)", wasm_bytes.len());

		match Module::validate(&self.engine, wasm_bytes) {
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
	///
	/// # Errors
	///
	/// Returns an error when the registered instance count has reached
	/// `max_instances`.
	pub async fn RegisterInstance(&self, instance_id:String) -> Result<()> {
		let mut instances = self.instances.write().await;

		// Check the configured instance ceiling.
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
		self.memory_manager.write().await.ReserveInitialMemory(&instance_id);

		Ok(())
	}

	/// Unregister an instance
	pub async fn UnregisterInstance(&self, instance_id:&str) -> Result<bool> {
		let mut instances = self.instances.write().await;

		let pos = instances.iter().position(|id| id == instance_id);

		match pos {
			Some(pos) => {
				instances.remove(pos);

				drop(instances);

				// Release the memory bookkeeping this instance held so a
				// finished extension does not leave its grant counted
				// against the sandbox ceiling.
				let Freed = self
					.memory_manager
					.write()
					.await
					.DeallocateAllForInstance(instance_id);

				if Freed > 0 {
					dev_log!(
						"wasm",
						"Released {} allocation(s) for unregistered instance \
						 {}",
						Freed,
						instance_id
					);
				}

				Ok(true)
			},

			None => Ok(false),
		}
	}

	/// Get the number of active instances
	pub async fn InstanceCount(&self) -> usize {
		self.instances.read().await.len()
	}

	/// Shutdown the runtime and cleanup resources
	pub async fn shutdown(&self) -> Result<()> {
		dev_log!("wasm", "Shutting down WASM runtime");

		// End the epoch ticker's lifetime along with the engine it drives.
		self.epoch_ticker_stop.store(true, Ordering::Relaxed);

		let InstanceCount = self.InstanceCount().await;

		if InstanceCount > 0 {
			dev_log!(
				"wasm",
				"warn: shutting down with {} active instances",
				InstanceCount
			);
		}

		// Release the memory manager's bookkeeping for every live instance.
		let InstanceIDs = self.instances.read().await.clone();

		{
			let mut MemoryManager = self.memory_manager.write().await;

			for ID in &InstanceIDs {
				let Freed = MemoryManager.DeallocateAllForInstance(ID);

				if Freed > 0 {
					dev_log!(
						"wasm",
						"Released {} allocation(s) for instance {}",
						Freed,
						ID
					);
				}
			}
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

	/// Asserts a runtime can be created with the default configuration.
	#[tokio::test]
	async fn test_wasm_runtime_creation() {
		assert!(WASMRuntime::new(WASMConfig::default()).await.is_ok());
	}

	/// Asserts the default config enables WASI and sets a 512 MB memory limit.
	#[tokio::test]
	async fn test_wasm_config_default() {
		let config = WASMConfig::default();

		assert!(config.enable_wasi);

		assert_eq!(config.memory_limit_mb, 512);
	}

	/// Asserts a store can be created from the default runtime.
	#[tokio::test]
	async fn test_create_store() {
		assert!(
			WASMRuntime::new(WASMConfig::default())
				.await
				.unwrap()
				.CreateStore()
				.is_ok()
		);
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
	fn SandboxLimits(
		max_instances:usize,

		max_tables:usize,

		max_table_size:u32,
	) -> MemoryLimits {
		MemoryLimits {
			max_instances,

			max_table_size,

			max_tables,
			..MemoryLimits::default()
		}
	}

	/// Asserts a configured `max_instances` of 2 refuses the third
	/// instantiation.
	#[tokio::test]
	async fn test_configured_max_instances_is_enforced() {
		// `max_instances = 2` must refuse the third instantiation.
		let runtime = WASMRuntime::NewWithLimits(
			WASMConfig::default(),
			SandboxLimits(2, 10, 1024),
		)
		.await
		.unwrap();

		assert_eq!(runtime.limits().max_instances, 2);

		let module = Module::new(runtime.engine(), EmptyModule).unwrap();

		let mut store = runtime.CreateStore().unwrap();

		assert!(Instance::new(&mut store, &module, &[]).is_ok());

		assert!(Instance::new(&mut store, &module, &[]).is_ok());

		assert!(
			Instance::new(&mut store, &module, &[]).is_err(),
			"the third instantiation must be refused by the configured limit \
			 of 2"
		);
	}

	/// Asserts the default instance limit allows three instantiations.
	#[tokio::test]
	async fn test_default_max_instances_allows_third_instance() {
		// The same three instantiations under the default limit (100) succeed,
		// so the refusal above is the configured value and not an
		// engine-wide cap.
		let runtime = WASMRuntime::new(WASMConfig::default()).await.unwrap();

		assert_eq!(runtime.limits().max_instances, 100);

		let module = Module::new(runtime.engine(), EmptyModule).unwrap();

		let mut store = runtime.CreateStore().unwrap();

		for _ in 0..3 {
			assert!(Instance::new(&mut store, &module, &[]).is_ok());
		}
	}

	/// Asserts `max_tables = 1` refuses a second table while the default 10
	/// admits two.
	#[tokio::test]
	async fn test_configured_max_tables_is_enforced() {
		// One module-defined table per instantiation: `max_tables = 1` admits
		// one table and refuses the second, while the default of 10 admits
		// both.
		let module_bytes = OneTableModule;

		let tight = WASMRuntime::NewWithLimits(
			WASMConfig::default(),
			SandboxLimits(10, 1, 1024),
		)
		.await
		.unwrap();

		let module = Module::new(tight.engine(), module_bytes).unwrap();

		let mut store = tight.CreateStore().unwrap();

		assert!(Instance::new(&mut store, &module, &[]).is_ok());

		assert!(
			Instance::new(&mut store, &module, &[]).is_err(),
			"the second table must be refused by the configured limit of 1"
		);

		let loose = WASMRuntime::new(WASMConfig::default()).await.unwrap();

		assert_eq!(loose.limits().max_tables, 10);

		let module = Module::new(loose.engine(), module_bytes).unwrap();

		let mut store = loose.CreateStore().unwrap();

		assert!(Instance::new(&mut store, &module, &[]).is_ok());

		assert!(Instance::new(&mut store, &module, &[]).is_ok());
	}

	/// Asserts `max_table_size = 4` refuses a module whose table starts at 8
	/// elements.
	#[tokio::test]
	async fn test_configured_max_table_size_is_enforced() {
		// `max_table_size = 4` refuses a module whose table starts at 8
		// elements.
		let runtime = WASMRuntime::NewWithLimits(
			WASMConfig::default(),
			SandboxLimits(10, 10, 4),
		)
		.await
		.unwrap();

		let module = Module::new(runtime.engine(), TableOf8Module).unwrap();

		let mut store = runtime.CreateStore().unwrap();

		assert!(
			Instance::new(&mut store, &module, &[]).is_err(),
			"a table of 8 elements must be refused by the configured limit of \
			 4"
		);
	}

	/// Asserts a zero execution budget installs maximum fuel and lets a guest
	/// instantiate.
	#[tokio::test]
	async fn test_zero_execution_time_means_no_limit() {
		// `max_execution_time_ms = 0` disables the execution budget: fuel is
		// set to the maximum allowance (not 0, which traps on the first
		// instruction) and the epoch deadline is not zero (which Wasmtime
		// traps on immediately), so a guest runs instead of trapping at once.
		let config =
			WASMConfig { max_execution_time_ms:0, ..WASMConfig::default() };

		let runtime = WASMRuntime::new(config).await.unwrap();

		let mut store = runtime.CreateStore().unwrap();

		assert_eq!(
			store.get_fuel().unwrap(),
			u64::MAX,
			"a disabled budget must install the maximum fuel allowance"
		);

		assert!(
			Instance::new(
				&mut store,
				&Module::new(runtime.engine(), EmptyModule).unwrap(),
				&[]
			)
			.is_ok()
		);
	}

	/// Asserts an overflowing millisecond budget saturates fuel to `u64::MAX`.
	#[tokio::test]
	async fn test_fuel_conversion_saturates_on_overflow() {
		// `ms * 1000` cannot be expressed for u64::MAX; the conversion must
		// saturate rather than wrap to a tiny allowance.
		let config = WASMConfig {
			max_execution_time_ms:u64::MAX,
			..WASMConfig::default()
		};

		assert_eq!(
			WASMRuntime::new(config)
				.await
				.unwrap()
				.CreateStore()
				.unwrap()
				.get_fuel()
				.unwrap(),
			u64::MAX
		);
	}

	/// Asserts registering and unregistering an instance updates the count.
	#[tokio::test]
	async fn test_instance_registration() {
		let runtime = WASMRuntime::new(WASMConfig::default()).await.unwrap();

		runtime.RegisterInstance("test-instance".to_string()).await.unwrap();

		assert_eq!(runtime.InstanceCount().await, 1);

		runtime.UnregisterInstance("test-instance").await.unwrap();

		assert_eq!(runtime.InstanceCount().await, 0);
	}

	/// Exercises `ValidateModule` on an empty module without asserting the
	/// result.
	#[tokio::test]
	async fn test_validate_module() {
		let runtime = WASMRuntime::new(WASMConfig::default()).await.unwrap();

		// The 8-byte header is a valid empty module.
		let empty_wasm = vec![
			0x00, 0x61, 0x73, 0x6D, // Magic number
			0x01, 0x00, 0x00, 0x00, // Version 1
		];

		// Result intentionally unchecked; the test only exercises the call.
		let result = runtime.ValidateModule(&empty_wasm);
	}

	/// Asserts `shutdown` releases each registered instance's memory-manager
	/// allocations and empties the instance registry.
	#[tokio::test]
	async fn test_shutdown_releases_instance_allocations() {
		let Runtime = WASMRuntime::new(WASMConfig::default()).await.unwrap();

		Runtime.RegisterInstance("instance-1".to_string()).await.unwrap();

		{
			let Shared = Runtime.MemoryManager();

			let mut Manager = Shared.write().await;

			Manager
				.AllocateMemory("instance-1", "linear", 1024)
				.expect("allocation");
		}

		assert!(Runtime.MemoryManager().read().await.CurrentUsageBytes() > 0);

		Runtime.shutdown().await.unwrap();

		assert_eq!(Runtime.MemoryManager().read().await.CurrentUsageBytes(), 0);

		assert_eq!(Runtime.InstanceCount().await, 0);
	}

	/// WASI capability grants are deny-by-default and each builder method
	/// records exactly its own grant.
	#[test]
	fn test_wasi_capabilities_are_denied_by_default_and_granted_explicitly() {
		let Defaults = WASMConfig::default();

		assert!(Defaults.enable_wasi);

		assert_eq!(Defaults.wasi_capabilities, WasiCapabilities::default());

		assert!(Defaults.wasi_capabilities.preopened_dirs.is_empty());

		assert!(Defaults.wasi_capabilities.env.is_empty());

		assert!(Defaults.wasi_capabilities.args.is_empty());

		assert!(!Defaults.wasi_capabilities.inherit_env);

		assert!(!Defaults.wasi_capabilities.inherit_args);

		assert!(!Defaults.wasi_capabilities.inherit_stdio);

		assert!(!Defaults.wasi_capabilities.allow_network);

		let mut Config = WASMConfig::default();

		Config
			.GrantWasiDir("/host/data", "/guest/data", true)
			.GrantWasiEnv("LAND", "1")
			.GrantWasiArg("--flag")
			.InheritWasiEnv()
			.InheritWasiArgs()
			.InheritWasiStdio()
			.AllowWasiNetwork();

		assert_eq!(
			Config.wasi_capabilities.preopened_dirs,
			vec![WasiPreopenDir {
				guest_path:"/guest/data".to_string(),
				host_path:PathBuf::from("/host/data"),
				read_write:true,
			}]
		);

		assert_eq!(
			Config.wasi_capabilities.env,
			vec![("LAND".to_string(), "1".to_string())]
		);

		assert_eq!(Config.wasi_capabilities.args, vec!["--flag".to_string()]);

		assert!(Config.wasi_capabilities.inherit_env);

		assert!(Config.wasi_capabilities.inherit_args);

		assert!(Config.wasi_capabilities.inherit_stdio);

		assert!(Config.wasi_capabilities.allow_network);
	}
}

impl std::fmt::Debug for WASMRuntime {
	fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "WASMRuntime")
	}
}
