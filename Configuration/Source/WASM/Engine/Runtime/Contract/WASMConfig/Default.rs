//! # WASM::Engine::Runtime::Contract::WASMConfig::Default: default configuration
//!
//! ## Contract
//!
//! - `Default` uses the default memory limit and execution time, WASI on, fuel
//!   on, threads and host memory off, and debug from `cfg!(debug_assertions)`.
//!
//! ## Limits
//!
//! - Same defaults for every runtime.

impl Default for WASMConfiguration {
	fn default() -> Self {
		Self {
			allow_host_memory: false,

			allow_threads: false,

			cache_dir: None,

			enable_debug: cfg!(debug_assertions),

			enable_cache: false,

			enable_fuel_metering: true,

			enable_wasi: true,

			lazy_compilation: false,

			max_execution_time_ms: DefaultMaxExecutionTimeMilliseconds,

			memory_limit_mb: DefaultMemoryLimitMB,

			optimized: true,

			wasi_capabilities: WasiCapabilities::default(),
		}
	}
}

use super::WASMConfiguration;
use crate::WASM::{
	Engine::Runtime::Contract::WasiCapabilities::ContractWasiCapabilities as WasiCapabilities,
	Limit::{
		DefaultMaxExecutionTimeMilliseconds::Const as DefaultMaxExecutionTimeMilliseconds,
		DefaultMemoryLimitMB::Const as DefaultMemoryLimitMB,
	},
};
