//! # WASM::Engine::MemoryManager::Methods::Accounting::AllocateMemory: Allocate memory for a WASM instance
//!
//! ## Contract
//!
//! - Allocate memory for a WASM instance.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineMemoryManager {
	/// Allocate memory for a WASM instance
	///
	/// # Errors
	///
	/// Returns an error when `ValidateRequest` fails or the allocation count
	/// has reached `max_memories`, or when the system clock is before the Unix
	/// epoch.
	pub fn AllocateMemory(
		&mut self,

		instance_id: &str,

		memory_type: &str,

		requested_bytes: u64,
	) -> Result<u64> {
		dev_log!(
			"wasm",
			"Allocating {} bytes for instance {} (type: {})",
			requested_bytes,
			instance_id,
			memory_type
		);

		let current_usage = self.CurrentUsageBytes();

		// Validate against limits
		self.limits
			.ValidateRequest(requested_bytes, current_usage)
			.context("Memory allocation validation failed")?;

		// Check allocation count limit
		if self.allocations.len() >= self.limits.max_memories {
			return Err(anyhow::anyhow!(
				"Maximum number of memory allocations reached: {}",
				self.limits.max_memories
			));
		}

		// Create allocation record
		let allocation = MemoryAllocation {
			allocated_at: Hosted::Time::Unix_Millis::Checked(
				Hosted::Time::System_Clock::System_Clock::System_Time_Now(),
			)
			.map(|Millis| Millis / 1000)
			.ok_or_else(|| {
				anyhow::anyhow!("system clock is before the Unix epoch")
			})?,

			id: format!("alloc-{}", Hosted::Identity::UUID::Mint()),

			instance_id: instance_id.to_string(),

			is_shared: false,

			// `ValidateRequest` guarantees the sum fits, but `current_usage`
			// can already exceed the ceiling through the configured initial
			// reservation, so saturate rather than underflow.
			max_size_bytes: self
				.limits
				.MaxMemoryBytes()
				.saturating_sub(current_usage),

			memory_type: memory_type.to_string(),

			size_bytes: requested_bytes,
		};

		self.allocations.push(allocation);

		// Update stats
		Arc::make_mut(&mut self.stats).RecordAllocation(requested_bytes);

		// Update peak usage
		let new_peak = self.CurrentUsageBytes();

		if new_peak > self.peak_usage.load(Ordering::Relaxed) {
			self.peak_usage.store(new_peak, Ordering::Relaxed);
		}

		dev_log!(
			"wasm",
			"Memory allocated successfully. Total usage: {} MB",
			self.CurrentUsageMB()
		);

		Ok(requested_bytes)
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
