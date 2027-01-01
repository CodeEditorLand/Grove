//! # WASM::Engine::MemoryManager::Contract::MemoryLimits::MaxMemoryBytes: Convert max memory to bytes
//!
//! ## Contract
//!
//! - Convert max memory to bytes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ContractMemoryLimits {

	/// Convert max memory to bytes
	pub fn MaxMemoryBytes(&self) -> u64 { self.max_memory_mb * 1024 * 1024 }
}

use super::ContractMemoryLimits;
