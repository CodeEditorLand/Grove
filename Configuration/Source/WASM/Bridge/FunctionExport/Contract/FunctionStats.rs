//! # WASM::Bridge::FunctionExport::Contract::FunctionStats: call statistics
//!
//! ## Contract
//!
//! - `ContractFunctionStats`: call count, total execution nanoseconds, last
//!   call timestamp and error count.
//!
//! ## Limits
//!
//! - Updated by the export wrapper only when `enable_stats` is on.

/// Function statistics
#[derive(Debug, Clone, Default)]
pub struct ContractFunctionStats {
	/// Number of times called
	pub call_count: u64,

	/// Total execution time in nanoseconds
	pub total_execution_ns: u64,

	/// Last call timestamp
	pub last_call_at: Option<u64>,

	/// Number of errors
	pub error_count: u64,
}

// Kind subject for one exported function call-statistics row.
Common::Define_Notice_Kind!(
	FunctionStatsKind,
	"GroveFunctionStats",
	ContractFunctionStats,
	Columns =
		["call_count", "total_execution_ns", "last_call_at", "error_count"]
);

/// Canonical Container row for one exported function call-statistics row.
pub type FunctionStatsRow = Common::Notice::Container<FunctionStatsKind>;
