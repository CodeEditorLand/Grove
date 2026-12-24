//! # WASM::Engine::MemoryManager::Methods::Accessors::CurrentUsageBytes: Get current memory usage in bytes
//!
//! ## Contract
//!
//! - Get current memory usage in bytes.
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
	/// Get current memory usage in bytes
	pub fn CurrentUsageBytes(&self) -> u64 {
		self.allocations.iter().map(|a| a.size_bytes).sum()
	}
}
