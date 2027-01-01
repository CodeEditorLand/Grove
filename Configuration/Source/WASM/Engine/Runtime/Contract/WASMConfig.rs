//! # WASM::Engine::Runtime::Contract::WASMConfig: runtime configuration
//!
//! ## Contract
//!
//! - `WASMConfiguration`: memory limit, max execution time, WASI, debug,
//!   threads, host-memory, fuel, lazy-compilation, cache and optimization
//!   flags, plus the WASI capability grants.
//! - `Default` uses `DefaultMemoryLimitMB`,
//!   `DefaultMaxExecutionTimeMilliseconds`, WASI on, fuel on, threads and host
//!   memory off, debug from `cfg!(debug_assertions)`.
//! - `Methods::Wasi` adds grants: `GrantWasiDir`, `GrantWasiEnv`,
//!   `GrantWasiArg`, `InheritWasiEnv`, `InheritWasiArgs`, `InheritWasiStdio`
//!   and `AllowWasiNetwork`.
//! - `Methods::Configuration::ApplyToEngineBuilder` applies the engine
//!   settings: `optimized` selects `OptLevel::Speed` or `OptLevel::None`;
//!   `enable_cache`/`cache_dir` install wasmtime's engine-wide compilation
//!   cache. `Methods::Configuration::FuelAllowance` converts
//!   `max_execution_time_ms` into wasmtime fuel units (`0` ms means `u64::MAX`,
//!   otherwise `ms * FuelUnitsPerMillisecond` saturating).
//!
//! ## Limits
//!
//! - `lazy_compilation` is advisory (wasmtime 52 has no lazy compilation).
//! - `allow_host_memory` is advisory: wasmtime has no guest-to-host-memory
//!   access switch, so requesting it logs a warning and grants nothing.
//! - `max_execution_time_ms` is the wall-clock budget enforced by the epoch
//!   deadline. Fuel is a deterministic instruction-count allowance (most
//!   WebAssembly instructions consume 1 unit; `nop`/`drop`/`block`/`loop`
//!   consume 0; variable operators may charge per byte/element/page), not
//!   nanoseconds; see `FuelUnitsPerMillisecond` for the exact units and the
//!   upper-bound policy rate used for the conversion.

pub mod Default;

pub mod Methods;

/// Configuration for the WASM runtime
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WASMConfiguration {
	/// Memory limit in MB for WASM modules
	pub memory_limit_mb: u64,

	/// Maximum execution time in milliseconds
	pub max_execution_time_ms: u64,

	/// Enable WASI (WebAssembly System Interface)
	pub enable_wasi: bool,

	/// Enable debugging support
	pub enable_debug: bool,

	/// Allow WASM modules to spawn threads
	pub allow_threads: bool,

	/// Allow WASM modules to access host memory
	pub allow_host_memory: bool,

	/// Enable fuel metering for execution limits
	pub enable_fuel_metering: bool,

	/// WASI preview1 capability grants; denied by default.
	pub wasi_capabilities: WasiCapabilities,

	/// Request lazy compilation (advisory: wasmtime 52 compiles eagerly).
	pub lazy_compilation: bool,

	/// Enable the engine-wide wasmtime compilation cache.
	pub enable_cache: bool,

	/// Directory for the wasmtime compilation cache. A relative path is
	/// resolved against the process working directory.
	pub cache_dir: Option<PathBuf>,

	/// Optimize compiled code; `false` compiles at `OptLevel::None`.
	pub optimized: bool,
}

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::WASM::Engine::Runtime::Contract::WasiCapabilities::ContractWasiCapabilities as WasiCapabilities;
