//! # WASM::Engine::MemoryManager::Contract::MemoryStats: memory statistics
//!
//! ## Contract
//!
//! - `ContractMemoryStats`: total allocated bytes/MB, allocation and
//!   deallocation counts and peak usage bytes/MB.
//! - `RecordAllocation`, `RecordDeallocation` and `RecordGrowth` update the
//!   counters and peak usage; `Default` zeroes them.
//!
//! ## Limits
//!
//! - Bookkeeping only; no histogram.

pub mod Default;

pub mod RecordAllocation;

pub mod RecordDeallocation;

pub mod RecordGrowth;

/// Memory statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractMemoryStats {
	/// Total memory allocated in bytes
	pub total_allocated: u64,

	/// Total memory allocated in MB
	pub total_allocated_mb: f64,

	/// Number of memory allocations
	pub allocation_count: usize,

	/// Number of memory deallocations
	pub deallocation_count: usize,

	/// Peak memory usage in bytes
	pub peak_memory_bytes: u64,

	/// Peak memory usage in MB
	pub peak_memory_mb: f64,
}

use serde::{Deserialize, Serialize};
