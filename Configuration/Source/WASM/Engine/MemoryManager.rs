//! # WASM::Engine::MemoryManager: memory allocation and limits
//!
//! ## Contract
//!
//! - `Contract::MemoryLimits::ContractMemoryLimits`: `max_memory_mb`,
//!   `initial_memory_mb`, `max_table_size`, `max_memories`, `max_tables` and
//!   `max_instances`; `Default` is 512 MB max, 64 MB initial, table size 1024,
//!   10 memories, 10 tables and 100 instances; `new(max_memory_mb,
//!   initial_memory_mb, max_instances)` sets those three and keeps the other
//!   defaults.
//! - `Contract::MemoryLimits::Validate::Fn() -> Result<()>`: refuses
//!   `initial_memory_mb > max_memory_mb` (mechanism: `Result`);
//!   `ValidateRequest::Fn(requested_bytes, current_usage) -> Result<()>`:
//!   refuses a sum that overflows `u64` or exceeds `MaxMemoryBytes` (mechanism:
//!   `Result`).
//! - `EngineMemoryManager`: tracks allocations in a `Vec` and statistics in an
//!   `Arc<MemoryStats>`; `Methods::Accounting::AllocateMemory` refuses a failed
//!   `ValidateRequest` or `allocations.len() >= max_memories` (mechanism:
//!   `Result`); `GrowMemory` refuses a missing allocation or failed validation
//!   (mechanism: `Result`); `DeallocateMemory` returns `Ok(false)` when no
//!   allocation matches.
//! - `Methods::Accounting::CanAllocate(requested_bytes)` returns `false` on
//!   overflow or when the sum exceeds the ceiling;
//!   `ReserveInitialMemory(instance_id)` books the configured initial grant
//!   without the ceiling check; `reset` clears allocations, stats and peak
//!   usage.
//!
//! ## Limits
//!
//! - Bookkeeping only: it does not allocate or constrain Wasmtime linear
//!   memory; `MemoryLimits::Validate` is not called by `Struct::new`.
//! - `DeallocateAllForInstance` and `GrowMemory` update `MemoryStats` and peak
//!   usage, but `GrowMemory` does not increment `allocation_count`.
//! - `AllocateMemory` enforces `max_memories` by counting every allocation
//!   record, including the initial reservation.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Contract`: `MemoryAllocation`, `MemoryLimits`, `MemoryStats`.
//! - `Methods`: `Accounting`, `Accessors`, `Construction`.
//! - `Test`: the memory manager tests.

pub mod Contract;

pub mod Methods;

#[cfg(test)]
mod Test;

/// WASM Memory Manager
#[derive(Debug)]
pub struct EngineMemoryManager {
	/// Configured limits for this manager.
	pub(in crate::WASM::Engine::MemoryManager) limits: MemoryLimits,

	/// Active allocation records.
	pub(in crate::WASM::Engine::MemoryManager) allocations:
		Vec<MemoryAllocation>,

	/// Running allocation statistics.
	pub(in crate::WASM::Engine::MemoryManager) stats: Arc<MemoryStats>,

	/// Peak tracked usage in bytes.
	pub(in crate::WASM::Engine::MemoryManager) peak_usage: Arc<AtomicU64>,
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use wasmtime::{Memory, MemoryType};

use crate::{
	WASM::Engine::MemoryManager::Contract::{
		MemoryAllocation::ContractMemoryAllocation as MemoryAllocation,
		MemoryLimits::ContractMemoryLimits as MemoryLimits,
		MemoryStats::ContractMemoryStats as MemoryStats,
	},
	dev_log,
};
