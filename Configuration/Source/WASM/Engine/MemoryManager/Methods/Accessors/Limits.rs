//! # WASM::Engine::MemoryManager::Methods::Accessors::Limits: Get the current memory limits
//!
//! ## Contract
//!
//! - Get the current memory limits.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineMemoryManager {

	/// Get the current memory limits
	pub fn limits(&self) -> &MemoryLimits { &self.limits }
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
