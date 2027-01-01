//! # WASM::Engine::MemoryManager::Methods::Accessors::UsagePercentage: Get memory usage percentage
//!
//! ## Contract
//!
//! - Get memory usage percentage.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineMemoryManager {

	/// Get memory usage percentage
	pub fn UsagePercentage(&self) -> f64 {
		(self.CurrentUsageBytes() as f64 / self.limits.MaxMemoryBytes() as f64)

			* 100.0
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
