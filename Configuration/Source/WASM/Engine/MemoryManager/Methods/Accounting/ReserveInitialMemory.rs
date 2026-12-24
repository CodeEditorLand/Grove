//! # WASM::Engine::MemoryManager::Methods::Accounting::ReserveInitialMemory: Book the configured initial allocation for an instance
//!
//! ## Contract
//!
//! - Book the configured initial allocation for an instance.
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
	/// Book the configured initial allocation for an instance.
	///
	/// `initial_memory_mb` is the memory the sandbox grants an instance at
	/// start-up. Wasmtime takes a guest's initial linear-memory size from the
	/// module's `MemoryType`, so the host cannot impose it on a guest-declared
	/// memory; what the host can do is record the grant as the instance's
	/// opening allocation, which is what this does. The reservation is
	/// per-instance and is not run through [`Self::ValidateRequest`]: the
	/// ceiling applies to the instance's own growth, not to the configured
	/// grant repeated across instances.
	///
	/// Returns the number of bytes reserved (0 when the configured initial
	/// allocation is 0).
	pub fn ReserveInitialMemory(&mut self, instance_id:&str) -> u64 {
		let bytes = self.limits.InitialMemoryBytes();

		if bytes == 0 {
			return 0;
		}

		let allocation = MemoryAllocation {
			allocated_at:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),

			id:format!("initial-{}", uuid::Uuid::new_v4()),

			instance_id:instance_id.to_string(),

			is_shared:false,

			max_size_bytes:self.limits.MaxMemoryBytes().saturating_sub(bytes),

			memory_type:"initial".to_string(),

			size_bytes:bytes,
		};

		self.allocations.push(allocation);

		Arc::make_mut(&mut self.stats).RecordAllocation(bytes);

		let new_peak = self.CurrentUsageBytes();

		if new_peak > self.peak_usage.load(Ordering::Relaxed) {
			self.peak_usage.store(new_peak, Ordering::Relaxed);
		}

		dev_log!(
			"wasm",
			"Reserved configured initial allocation of {} bytes for instance \
			 {}",
			bytes,
			instance_id
		);

		bytes
	}
}
