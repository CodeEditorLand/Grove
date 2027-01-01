//! # WASM::WASMStats: the runtime statistics snapshot
//!
//! ## Contract
//!
//! - `WASMWASMStats`: counts of loaded modules, active instances, total memory,
//!   total execution time and function calls.
//! - `Default`: starts every field at zero.
//!
//! ## Limits
//!
//! - A plain snapshot; it does not sample the runtime itself.

pub mod Default;

/// WASM runtime statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WASMWASMStats {
	/// Number of loaded modules
	pub modules_loaded: usize,

	/// Number of active instances
	pub active_instances: usize,

	/// Total memory used ( MB)
	pub total_memory_mb: u64,

	/// Total execution time (ms)
	pub total_execution_time_ms: u64,

	/// Number of function calls
	pub function_calls: u64,
}

// Kind subject for one WASM runtime statistics snapshot row.
Common::Define_Notice_Kind!(
	WASMStatsKind,
	"GroveWASMStats",
	WASMWASMStats,
	Columns = [
		"modules_loaded",
		"active_instances",
		"total_memory_mb",
		"total_execution_time_ms",
		"function_calls"
	]
);

/// Canonical Container row for one WASM runtime statistics snapshot.
pub type WASMStatsRow = Common::Notice::Container<WASMStatsKind>;

use serde::{Deserialize, Serialize};
