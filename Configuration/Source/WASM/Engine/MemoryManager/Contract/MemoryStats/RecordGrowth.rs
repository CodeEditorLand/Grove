//! # WASM::Engine::MemoryManager::Contract::MemoryStats::RecordGrowth: Update stats with growth of an existing allocation
//!
//! ## Contract
//!
//! - Update stats with growth of an existing allocation.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ContractMemoryStats {
	/// Update stats with growth of an existing allocation.
	pub fn RecordGrowth(&mut self, size_bytes: u64) {
		self.total_allocated = self.total_allocated.saturating_add(size_bytes);

		if self.total_allocated > self.peak_memory_bytes {
			self.peak_memory_bytes = self.total_allocated;
		}

		self.total_allocated_mb =
			self.total_allocated as f64 / (1024.0 * 1024.0);

		self.peak_memory_mb = self.peak_memory_bytes as f64 / (1024.0 * 1024.0);
	}
}

use super::ContractMemoryStats;
