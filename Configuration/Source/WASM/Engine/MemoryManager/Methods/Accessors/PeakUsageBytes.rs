//! # WASM::Engine::MemoryManager::Methods::Accessors::PeakUsageBytes: Get peak memory usage
//!
//! ## Contract
//!
//! - Get peak memory usage.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineMemoryManager {

	/// Get peak memory usage
	pub fn PeakUsageBytes(&self) -> u64 {
		self.peak_usage.load(Ordering::Relaxed)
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
