//! # WASM::Engine::MemoryManager::Methods::Accessors::UsagePercentage: Get memory usage percentage
//!
//! ## Contract
//!
//! - Get memory usage percentage.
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
	/// Get memory usage percentage
	pub fn UsagePercentage(&self) -> f64 {
		(self.CurrentUsageBytes() as f64 / self.limits.MaxMemoryBytes() as f64)
			* 100.0
	}
}
