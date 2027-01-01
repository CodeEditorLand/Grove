//! # WASM::Engine::MemoryManager::Methods::Accounting::GrowMemory: Grow existing memory allocation
//!
//! ## Contract
//!
//! - Grow existing memory allocation.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineMemoryManager {

	/// Grow existing memory allocation
	///
	/// # Errors
	///
	/// Returns an error when the allocation is not found or `ValidateRequest`
	/// fails for the additional bytes.
	pub fn GrowMemory(
		&mut self,

		instance_id:&str,

		memory_id:&str,

		additional_bytes:u64,
	) -> Result<u64> {
		dev_log!(
			"wasm",

			"Growing memory {} for instance {} by {} bytes",

			memory_id,

			instance_id,

			additional_bytes
		);

		// Calculate current usage before mutable borrow
		let current_usage = self.CurrentUsageBytes();

		let allocation = self
			.allocations
			.iter_mut()
			.find(|a| a.instance_id == instance_id && a.id == memory_id)
			.ok_or_else(|| anyhow::anyhow!("Memory allocation not found"))?;

		// Validate against limits
		self.limits
			.ValidateRequest(additional_bytes, current_usage)
			.context("Memory growth validation failed")?;

		allocation.size_bytes =
			allocation.size_bytes.saturating_add(additional_bytes);

		let NewSize = allocation.size_bytes;

		Arc::make_mut(&mut self.stats).RecordGrowth(additional_bytes);

		let new_peak = self.CurrentUsageBytes();

		if new_peak > self.peak_usage.load(Ordering::Relaxed) {
			self.peak_usage.store(new_peak, Ordering::Relaxed);
		}

		dev_log!(
			"wasm",

			"Memory grown successfully. New size: {} bytes",

			NewSize
		);

		Ok(NewSize)
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use anyhow::{Context, Result};

use serde::{Deserialize, Serialize};

use wasmtime::{Memory, MemoryType};

use crate::{
	WASM::Engine::MemoryManager::{
		Contract::{
			MemoryAllocation::ContractMemoryAllocation as MemoryAllocation,
			MemoryLimits::ContractMemoryLimits as MemoryLimits,
			MemoryStats::ContractMemoryStats as MemoryStats,
		},
		EngineMemoryManager,
	},
	dev_log,
};
