//! # WASM::Engine::MemoryManager::Methods::Accessors::CurrentUsageMB: Get current memory usage in MB
//!
//! ## Contract
//!
//! - Get current memory usage in MB.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get current memory usage in MB
	pub fn CurrentUsageMB(&self) -> f64 {
		self.CurrentUsageBytes() as f64 / (1024.0 * 1024.0)
	}
}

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
