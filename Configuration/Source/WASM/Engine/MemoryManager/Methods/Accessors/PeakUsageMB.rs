//! # WASM::Engine::MemoryManager::Methods::Accessors::PeakUsageMB: Get peak memory usage in MB
//!
//! ## Contract
//!
//! - Get peak memory usage in MB.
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
	/// Get peak memory usage in MB
	pub fn PeakUsageMB(&self) -> f64 {
		self.peak_usage.load(Ordering::Relaxed) as f64 / (1024.0 * 1024.0)
	}
}
