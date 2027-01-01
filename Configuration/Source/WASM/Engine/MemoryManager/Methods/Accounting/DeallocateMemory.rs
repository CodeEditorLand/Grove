//! # WASM::Engine::MemoryManager::Methods::Accounting::DeallocateMemory: Deallocate memory for a WASM instance
//!
//! ## Contract
//!
//! - Deallocate memory for a WASM instance.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineMemoryManager {

	/// Deallocate memory for a WASM instance
	pub fn DeallocateMemory(
		&mut self,

		instance_id:&str,

		memory_id:&str,
	) -> Result<bool> {
		dev_log!(
			"wasm",

			"Deallocating memory {} for instance {}",

			memory_id,

			instance_id
		);

		let pos = self
			.allocations
			.iter()
			.position(|a| a.instance_id == instance_id && a.id == memory_id);

		match pos {
			Some(pos) => {
				let allocation = self.allocations.remove(pos);

				// Update stats
				Arc::make_mut(&mut self.stats)
					.RecordDeallocation(allocation.size_bytes);

				dev_log!(
					"wasm",

					"Memory deallocated successfully. Remaining usage: {} MB",

					self.CurrentUsageMB()
				);

				Ok(true)
			},

			None => {
				dev_log!(
					"wasm",

					"warn: memory allocation not found: {} for instance {}",

					memory_id,

					instance_id
				);

				Ok(false)
			},
		}
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use anyhow::{Context, Result};

use serde::{Deserialize, Serialize};

use wasmtime::{Memory, MemoryType};

use crate::{
	WASM::Engine::MemoryManager::{
		Contract::{
			MemoryAllocation::ContractMemoryAllocation as MemoryAllocation,
			MemoryLimits::ContractMemoryLimits as MemoryLimits,
			MemoryStats::ContractMemoryStats as MemoryStats,
		},
		EngineMemoryManager,
	},
	dev_log,
};
