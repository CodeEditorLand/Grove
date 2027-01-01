//! # WASM::Engine::MemoryManager::Methods::Accounting::GetAllocationsForInstance: Get all allocations for an instance
//!
//! ## Contract
//!
//! - Get all allocations for an instance.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineMemoryManager {

	/// Get all allocations for an instance
	pub fn GetAllocationsForInstance(
		&self,

		instance_id:&str,
	) -> Vec<&MemoryAllocation> {
		self.allocations
			.iter()
			.filter(|a| a.instance_id == instance_id)
			.collect()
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
