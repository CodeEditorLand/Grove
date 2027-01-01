//! # WASM::Engine::MemoryManager::Methods::Construction::New: Create a new memory manager with the given limits
//!
//! ## Contract
//!
//! - Create a new memory manager with the given limits.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineMemoryManager {
	/// Create a new memory manager with the given limits
	pub fn new(limits: MemoryLimits) -> Self {
		Self {
			allocations: Vec::new(),

			limits,

			peak_usage: Arc::new(AtomicU64::new(0)),

			stats: Arc::new(MemoryStats::default()),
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
