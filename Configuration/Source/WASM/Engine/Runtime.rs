//! # WASM::Engine::Runtime: WASMtime engine and store management
//!
//! ## Contract
//!
//! - `Contract::WASMConfig::WASMConfiguration`: memory limit, max execution
//!   time, WASI, debug, threads, host-memory and fuel flags; `Default` uses
//!   `DefaultMemoryLimitMB`, `DefaultMaxExecutionTimeMilliseconds`, WASI on,
//!   fuel on, threads and host memory off, debug from `cfg!(debug_assertions)`.
//! - `Contract::WasiCapabilities::ContractWasiCapabilities`: the
//!   deny-by-default WASI preview1 grants; preopened directories, environment
//!   variables, arguments, stdio inheritance, host env/args inheritance and
//!   network access are all off/empty by default. `GrantWasiDir`,
//!   `GrantWasiEnv`, `GrantWasiArg`, `InheritWasiEnv`, `InheritWasiArgs`,
//!   `InheritWasiStdio` and `AllowWasiNetwork` add grants.
//! - `WASMConfig::lazy_compilation` is advisory (wasmtime 52 has no lazy
//!   compilation); `optimized` selects `OptLevel::Speed` or `OptLevel::None`;
//!   `enable_cache`/`cache_dir` install wasmtime's engine-wide compilation
//!   cache.
//! - `Methods::Construction::New(config) -> Result<Self>`: derives limits
//!   (initial 75% of `memory_limit_mb`, other fields from
//!   `MemoryLimits::default`) and delegates to `NewWithLimits`;
//!   `NewWithLimits(config, limits) -> Result<Self>` refuses invalid limits via
//!   `limits.validate()` (mechanism: `Result`) and logs a warning when
//!   `limits.max_memory_mb` differs from `config.memory_limit_mb` (the sandbox
//!   limits win).
//! - `MUST` spawn an epoch ticker at `EpochTickMilliseconds` (100 ms) on the
//!   current tokio runtime when one exists; without a runtime it degrades to
//!   fuel-only with a warning.
//! - `Methods::Store::CreateStore() -> Result<Store<StoreData>>`: installs
//!   `StoreLimits` from `limits`, sets the epoch deadline
//!   (`max_execution_time_ms == 0` means `u64::MAX` ticks, otherwise
//!   ceiling-divided ticks) and sets fuel when enabled from
//!   `WASMConfig::FuelAllowance` (`0` ms means `u64::MAX`, otherwise `ms *
//!   FuelUnitsPerMillisecond` saturating). Builds the WASI preview1 context
//!   from `config.wasi_capabilities`; a preopened directory that cannot be
//!   opened refuses the store (mechanism: `Result`).
//! - `Methods::Store::CreateLinker(async_support) ->
//!   Result<Linker<StoreData>>`: adds WASI preview1 sync imports when
//!   `enable_wasi`, enables shadowing when `async_support` is true.
//! - `Methods::Module::CompileModule` refuses uncompilable bytes (mechanism:
//!   `Result`); `ValidateModule` returns `Ok(false)` for an invalid module;
//!   `Methods::Instances::RegisterInstance` refuses at `max_instances`
//!   (mechanism: `Result`) and books the initial allocation;
//!   `UnregisterInstance` returns `Ok(false)` when absent and releases the
//!   instance's memory-manager allocations; `shutdown` sets the ticker stop
//!   flag and clears instances.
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
//! - Fuel is a deterministic instruction-count allowance, not wall-clock time:
//!   wasmtime charges one unit per executed WebAssembly instruction (with
//!   zero-cost structural operators and variable per-byte/per-element costs).
//!   `FuelUnitsPerMillisecond` documents the upper-bound policy rate used to
//!   derive it from `max_execution_time_ms`; the epoch deadline is the
//!   authoritative wall-clock bound. Without a tokio runtime for the epoch
//!   ticker, fuel is the only bound and the time estimate is loose.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Contract`: `EpochTickMilliseconds`, `FuelUnitsPerMillisecond`,
//!   `StoreData`, `WASMConfig`, `WasiCapabilities`, `WasiPreopenDir`.
//! - `Debug`: the `Debug` impl.
//! - `Methods`: `Accessors`, `Construction`, `Instances`, `Module`, `Store`.
//! - `Test`: the runtime tests.

pub mod Contract;

pub mod Debug;

pub mod Methods;

#[cfg(test)]
mod Test;

/// WASM Runtime - manages WASMtime engine and stores
#[derive(Clone)]
pub struct EngineRuntime {
	/// WASMtime engine driving compilation and stores.
	pub(in crate::WASM::Engine::Runtime) engine: Engine,

	/// Configuration used to build the engine and stores.
	pub(in crate::WASM::Engine::Runtime) config: WASMConfig,

	/// The sandbox policy this runtime enforces.
	///
	/// Held as a plain clone rather than read back through the
	/// `memory_manager` lock: [`Self::CreateStore`] is synchronous and must
	/// install these values into the store's `StoreLimits` without awaiting a
	/// tokio `RwLock`.
	pub(in crate::WASM::Engine::Runtime) limits: MemoryLimits,

	/// Memory manager shared with transports and callers.
	pub(in crate::WASM::Engine::Runtime) memory_manager:
		Arc<RwLock<MemoryManagerImpl>>,

	/// Registered instance ids.
	pub(in crate::WASM::Engine::Runtime) instances: Arc<RwLock<Vec<String>>>,

	/// Shared stop flag set by `shutdown()` so the epoch ticker exits promptly
	/// instead of lingering until the runtime is dropped.
	pub(in crate::WASM::Engine::Runtime) epoch_ticker_stop: Arc<AtomicBool>,

	/// Keepalive held only by this runtime. The ticker holds a `Weak` to it,
	/// so the ticker's lifetime ends together with the last handle to this
	/// runtime (and therefore with the engine it drives).
	pub(in crate::WASM::Engine::Runtime) ticker_keepalive: Arc<()>,
}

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

use crate::WASM::Engine::{
	MemoryManager::{
		Contract::MemoryLimits::ContractMemoryLimits as MemoryLimits,
		EngineMemoryManager as MemoryManagerImpl,
	},
	Runtime::Contract::WASMConfig::WASMConfiguration as WASMConfig,
};
