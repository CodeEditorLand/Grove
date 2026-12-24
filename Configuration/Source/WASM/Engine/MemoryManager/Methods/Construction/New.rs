//! # WASM::Engine::MemoryManager::Methods::Construction::New: Create a new memory manager with the given limits
//!
//! ## Contract
//!
//! - Create a new memory manager with the given limits.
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
	/// Create a new memory manager with the given limits
	pub fn new(limits:MemoryLimits) -> Self {
		Self {
			allocations:Vec::new(),

			limits,

			peak_usage:Arc::new(AtomicU64::new(0)),

			stats:Arc::new(MemoryStats::default()),
		}
	}
}
