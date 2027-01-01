//! # Transport::Channel::WASMTransport::Contract::FunctionCallStats: function call counters
//!
//! ## Contract
//!
//! - `ContractFunctionCallStats`: call count, total execution microseconds,
//!   last call timestamp and error count.
//! - `RecordCall` increments the counters and records the time; `RecordError`
//!   increments the error count; `Default` zeroes them.
//!
//! ## Limits
//!
//! - Counters only; no per-function breakdown.

pub mod Default;

pub mod RecordCall;

pub mod RecordError;

/// Statistics for function calls
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractFunctionCallStats {
	/// Number of calls
	pub call_count: u64,

	/// Total execution time in microseconds
	pub total_time_us: u64,

	/// Last call timestamp
	pub last_call_at: Option<u64>,

	/// Number of errors
	pub error_count: u64,
}

use serde::{Deserialize, Serialize};
