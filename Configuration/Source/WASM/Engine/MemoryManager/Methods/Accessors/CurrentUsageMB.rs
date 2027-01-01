//! # WASM::Engine::MemoryManager::Methods::Accessors::CurrentUsageMB: Get current memory usage in MB
//!
//! ## Contract
//!
//! - Get current memory usage in MB.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineMemoryManager {

	/// Get current memory usage in MB
	pub fn CurrentUsageMB(&self) -> f64 {
		self.CurrentUsageBytes() as f64 / (1024.0 * 1024.0)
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
