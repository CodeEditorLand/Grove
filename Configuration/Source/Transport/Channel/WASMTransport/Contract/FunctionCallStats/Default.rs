//! # Transport::Channel::WASMTransport::Contract::FunctionCallStats::Default: zeroed stats
//!
//! ## Contract
//!
//! - `Default` builds zeroed counters with `last_call_at: None`.
//!
//! ## Limits
//!
//! - Same as `Default` for the counters only.

impl Default for ContractFunctionCallStats {
	fn default() -> Self {
		Self {
			call_count: 0,

			error_count: 0,

			last_call_at: None,

			total_time_us: 0,
		}
	}
}

use super::ContractFunctionCallStats;
