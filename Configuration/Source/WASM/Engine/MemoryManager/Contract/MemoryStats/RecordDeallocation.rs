//! # WASM::Engine::MemoryManager::Contract::MemoryStats::RecordDeallocation: Update stats with deallocation
//!
//! ## Contract
//!
//! - Update stats with deallocation.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ContractMemoryStats {

	/// Update stats with deallocation
	pub fn RecordDeallocation(&mut self, size_bytes:u64) {
		self.total_allocated = self.total_allocated.saturating_sub(size_bytes);

		self.deallocation_count += 1;

		self.total_allocated_mb =
			self.total_allocated as f64 / (1024.0 * 1024.0);
	}
}

use super::ContractMemoryStats;
