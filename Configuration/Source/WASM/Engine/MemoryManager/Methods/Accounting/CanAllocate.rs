//! # WASM::Engine::MemoryManager::Methods::Accounting::CanAllocate: Check if memory can be allocated
//!
//! ## Contract
//!
//! - Check if memory can be allocated.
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
	/// Check if memory can be allocated
	pub fn CanAllocate(&self, requested_bytes:u64) -> bool {
		let current = self.CurrentUsageBytes();

		// Same overflow hazard as `ValidateRequest`: a wrapped sum would
		// answer "yes" to a request the ceiling cannot hold.
		match current.checked_add(requested_bytes) {
			Some(total) => total <= self.limits.MaxMemoryBytes(),

			None => false,
		}
	}
}
