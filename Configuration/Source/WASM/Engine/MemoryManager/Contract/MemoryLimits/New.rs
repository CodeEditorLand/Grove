//! # WASM::Engine::MemoryManager::Contract::MemoryLimits::New: Create custom memory limits
//!
//! ## Contract
//!
//! - Create custom memory limits.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ContractMemoryLimits {
	/// Create custom memory limits
	pub fn new(
		max_memory_mb: u64,

		initial_memory_mb: u64,

		max_instances: usize,
	) -> Self {
		Self {
			initial_memory_mb,

			max_instances,

			max_memory_mb,
			..Default::default()
		}
	}
}

use super::ContractMemoryLimits;
