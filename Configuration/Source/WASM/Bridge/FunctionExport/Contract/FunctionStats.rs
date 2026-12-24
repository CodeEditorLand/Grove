//! # WASM::Bridge::FunctionExport::Contract::FunctionStats: call statistics
//!
//! ## Contract
//!
//! - `Struct`: call count, total execution nanoseconds, last call timestamp
//!   and error count.
//!
//! ## Limits
//!
//! - Updated by the export wrapper only when `enable_stats` is on.

/// Function statistics
#[derive(Debug, Clone, Default)]
pub struct Struct {
	/// Number of times called
	pub call_count:u64,

	/// Total execution time in nanoseconds
	pub total_execution_ns:u64,

	/// Last call timestamp
	pub last_call_at:Option<u64>,

	/// Number of errors
	pub error_count:u64,
}

/// Export configuration for WASM functions
