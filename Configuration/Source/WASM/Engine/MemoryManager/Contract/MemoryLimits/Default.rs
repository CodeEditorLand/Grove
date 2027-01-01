//! # WASM::Engine::MemoryManager::Contract::MemoryLimits::Default: default limits
//!
//! ## Contract
//!
//! - `Default`: 512 MB max, 64 MB initial, table size 1024, 10 memories, 10
//!   tables and 100 instances.
//!
//! ## Limits
//!
//! - Same defaults for every manager.

impl Default for ContractMemoryLimits {
	fn default() -> Self {
		Self {
			initial_memory_mb: 64,

			max_instances: 100,

			max_memories: 10,

			max_memory_mb: 512,

			max_table_size: 1024,

			max_tables: 10,
		}
	}
}

use super::ContractMemoryLimits;
