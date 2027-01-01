//! # Transport::Channel::WASMTransport::Contract::FunctionCallStats::RecordError: record an error
//!
//! ## Contract
//!
//! - `Struct::RecordError(&mut self)`: increments the error count.
//!
//! ## Limits
//!
//! - Counter only.

impl ContractFunctionCallStats {

	/// Record a failed function call
	pub fn RecordError(&mut self) { self.error_count += 1; }
}

use super::ContractFunctionCallStats;
