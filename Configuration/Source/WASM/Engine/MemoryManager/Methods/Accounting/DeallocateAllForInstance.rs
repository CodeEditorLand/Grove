//! # WASM::Engine::MemoryManager::Methods::Accounting::DeallocateAllForInstance: Deallocate all memory for an instance
//!
//! ## Contract
//!
//! - Deallocate all memory for an instance.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Engine::MemoryManager::Struct;

use crate::WASM::Engine::MemoryManager::Contract::{MemoryAllocation::Struct as MemoryAllocation, MemoryLimits::Struct as MemoryLimits, MemoryStats::Struct as MemoryStats};

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use wasmtime::{Memory, MemoryType};

use crate::dev_log;

impl Struct {
	/// Deallocate all memory for an instance
	pub fn DeallocateAllForInstance(&mut self, instance_id:&str) -> usize {
		dev_log!(
			"wasm",
			"Deallocating all memory for instance {}",
			instance_id
		);

		let initial_count = self.allocations.len();

		let FreedBytes:u64 = self
			.allocations
			.iter()
			.filter(|a| a.instance_id == instance_id)
			.map(|a| a.size_bytes)
			.sum();

		self.allocations.retain(|a| a.instance_id != instance_id);

		let deallocated_count = initial_count - self.allocations.len();

		if deallocated_count > 0 {
			Arc::make_mut(&mut self.stats).RecordDeallocation(FreedBytes);

			dev_log!(
				"wasm",
				"Deallocated {} memory allocations for instance {}",
				deallocated_count,
				instance_id
			);
		}

		deallocated_count
	}
}
