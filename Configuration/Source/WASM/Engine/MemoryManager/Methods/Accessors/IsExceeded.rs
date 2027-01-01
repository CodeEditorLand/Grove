//! # WASM::Engine::MemoryManager::Methods::Accessors::IsExceeded: Check if memory limits are exceeded
//!
//! ## Contract
//!
//! - Check if memory limits are exceeded.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineMemoryManager {

	/// Check if memory limits are exceeded
	pub fn IsExceeded(&self) -> bool {
		self.CurrentUsageBytes() > self.limits.MaxMemoryBytes()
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
