//! # WASM::Engine::MemoryManager::Methods::Accounting::Reset: Reset all allocations and stats (use with caution)
//!
//! ## Contract
//!
//! - Reset all allocations and stats (use with caution).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Reset all allocations and stats (use with caution)
	pub fn reset(&mut self) {
		self.allocations.clear();

		self.stats = Arc::new(MemoryStats::default());

		self.peak_usage.store(0, Ordering::Relaxed);

		dev_log!("wasm", "Memory manager reset");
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
