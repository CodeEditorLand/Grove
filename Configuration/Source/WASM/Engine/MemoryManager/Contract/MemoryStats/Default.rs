//! # WASM::Engine::MemoryManager::Contract::MemoryStats::Default: zeroed stats
//!
//! ## Contract
//!
//! - `Default` zeroes every counter and peak field.
//!
//! ## Limits
//!
//! - Same as `Default` for the counters only.

impl Default for ContractMemoryStats {
	fn default() -> Self {
		Self {
			allocation_count: 0,

			deallocation_count: 0,

			peak_memory_bytes: 0,

			peak_memory_mb: 0.0,

			total_allocated: 0,

			total_allocated_mb: 0.0,
		}
	}
}

use super::ContractMemoryStats;
