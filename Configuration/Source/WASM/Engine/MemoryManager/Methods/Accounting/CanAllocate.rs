//! # WASM::Engine::MemoryManager::Methods::Accounting::CanAllocate: Check if memory can be allocated
//!
//! ## Contract
//!
//! - Check if memory can be allocated.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineMemoryManager {

	/// Check if memory can be allocated
	pub fn CanAllocate(&self, requested_bytes:u64) -> bool {
		let current = self.CurrentUsageBytes();

		// Same overflow hazard as `ValidateRequest`: a wrapped sum would
		// answer "yes" to a request the ceiling cannot hold.
		match current.checked_add(requested_bytes) {
			Some(total) => total <= self.limits.MaxMemoryBytes(),

			None => false,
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
