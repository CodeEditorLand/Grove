//! # WASM::Engine::MemoryManager::Contract::MemoryLimits::InitialMemoryBytes: Convert initial memory to bytes
//!
//! ## Contract
//!
//! - Convert initial memory to bytes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ContractMemoryLimits {

	/// Convert initial memory to bytes
	pub fn InitialMemoryBytes(&self) -> u64 {
		self.initial_memory_mb * 1024 * 1024
	}
}

use super::ContractMemoryLimits;
