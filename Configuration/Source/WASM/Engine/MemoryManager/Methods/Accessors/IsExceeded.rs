//! # WASM::Engine::MemoryManager::Methods::Accessors::IsExceeded: Check if memory limits are exceeded
//!
//! ## Contract
//!
//! - Check if memory limits are exceeded.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Check if memory limits are exceeded
	pub fn IsExceeded(&self) -> bool {
		self.CurrentUsageBytes() > self.limits.MaxMemoryBytes()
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
