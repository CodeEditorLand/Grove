//! # WASM::Engine::MemoryManager::Methods::Accessors::PeakUsageBytes: Get peak memory usage
//!
//! ## Contract
//!
//! - Get peak memory usage.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get peak memory usage
	pub fn PeakUsageBytes(&self) -> u64 {
		self.peak_usage.load(Ordering::Relaxed)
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
