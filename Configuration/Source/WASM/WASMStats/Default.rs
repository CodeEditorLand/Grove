//! # WASM::WASMStats::Default: zeroed statistics
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: every count is zero.
//!
//! ## Limits
//!
//! - Does not sample any runtime.

impl Default for WASMWASMStats {
	fn default() -> Self {
		Self {
			active_instances: 0,

			function_calls: 0,

			modules_loaded: 0,

			total_execution_time_ms: 0,

			total_memory_mb: 0,
		}
	}
}

use super::WASMWASMStats;
