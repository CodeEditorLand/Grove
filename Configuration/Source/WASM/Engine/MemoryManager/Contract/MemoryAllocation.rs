//! # WASM::Engine::MemoryManager::Contract::MemoryAllocation: allocation record
//!
//! ## Contract
//!
//! - `ContractMemoryAllocation`: id, owning instance, memory type, size,
//!   maximum size, allocation timestamp and shared flag.
//!
//! ## Limits
//!
//! - Bookkeeping only; carries no Wasmtime memory handle.

/// Memory allocation record for tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractMemoryAllocation {
	/// Unique allocation identifier
	pub id: String,

	/// Instance ID that owns this memory
	pub instance_id: String,

	/// Memory type/identifier
	pub memory_type: String,

	/// Amount of memory allocated in bytes
	pub size_bytes: u64,

	/// Maximum size this allocation can grow to
	pub max_size_bytes: u64,

	/// Allocation timestamp
	pub allocated_at: u64,

	/// Whether this memory is shared
	pub is_shared: bool,
}

use serde::{Deserialize, Serialize};
