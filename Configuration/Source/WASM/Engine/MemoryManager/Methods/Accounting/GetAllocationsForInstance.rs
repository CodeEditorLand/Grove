//! # WASM::Engine::MemoryManager::Methods::Accounting::GetAllocationsForInstance: Get all allocations for an instance
//!
//! ## Contract
//!
//! - Get all allocations for an instance.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::WASM::Engine::MemoryManager::Struct;

use crate::WASM::Engine::MemoryManager::Contract::{MemoryAllocation::Struct as MemoryAllocation, MemoryLimits::Struct as MemoryLimits, MemoryStats::Struct as MemoryStats};

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use wasmtime::{Memory, MemoryType};

use crate::dev_log;

impl Struct {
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
