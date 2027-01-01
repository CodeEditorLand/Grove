//! # WASM::Engine::MemoryManager::Methods::Accessors::CurrentUsageBytes: Get current memory usage in bytes
//!
//! ## Contract
//!
//! - Get current memory usage in bytes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineMemoryManager {

	/// Get current memory usage in bytes
	pub fn CurrentUsageBytes(&self) -> u64 {
		self.allocations.iter().map(|a| a.size_bytes).sum()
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
