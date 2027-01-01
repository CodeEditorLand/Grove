//! # WASM::Engine::MemoryManager::Methods::Accessors::Stats: Get current memory statistics
//!
//! ## Contract
//!
//! - Get current memory statistics.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineMemoryManager {

	/// Get current memory statistics
	pub fn stats(&self) -> &MemoryStats { &self.stats }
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
