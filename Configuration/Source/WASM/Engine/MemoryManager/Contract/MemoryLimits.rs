//! # WASM::Engine::MemoryManager::Contract::MemoryLimits: memory limits
//!
//! ## Contract
//!
//! - `ContractMemoryLimits`: `max_memory_mb`, `initial_memory_mb`,
//!   `max_table_size`, `max_memories`, `max_tables` and `max_instances`.
//! - `Default`: 512 MB max, 64 MB initial, table size 1024, 10 memories, 10
//!   tables and 100 instances.
//! - `new(max_memory_mb, initial_memory_mb, max_instances)` sets those three
//!   and keeps the other defaults.
//! - `validate() -> Result<()>` refuses `initial_memory_mb > max_memory_mb`;
//!   `ValidateRequest(requested_bytes, current_usage) -> Result<()>` refuses a
//!   sum that overflows `u64` or exceeds `MaxMemoryBytes`.
//!
//! ## Limits
//!
//! - Bookkeeping only; does not allocate or constrain Wasmtime linear memory.

pub mod Default;

pub mod InitialMemoryBytes;

pub mod MaxMemoryBytes;

pub mod New;

pub mod Validate;

pub mod ValidateRequest;

/// Memory limits for WASM instances
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractMemoryLimits {
	/// Maximum memory per instance in MB
	pub max_memory_mb: u64,

	/// Initial memory allocation per instance in MB
	pub initial_memory_mb: u64,

	/// Maximum table size (number of elements)
	pub max_table_size: u32,

	/// Maximum number of memory instances
	pub max_memories: usize,

	/// Maximum number of table instances
	pub max_tables: usize,

	/// Maximum number of instances that can be created
	pub max_instances: usize,
}

use anyhow::Result;
use serde::{Deserialize, Serialize};
