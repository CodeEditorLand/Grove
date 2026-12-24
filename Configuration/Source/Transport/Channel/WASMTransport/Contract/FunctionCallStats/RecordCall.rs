//! # Transport::Channel::WASMTransport::Contract::FunctionCallStats::RecordCall: record a call
//!
//! ## Contract
//!
//! - `Struct::RecordCall(<TimeUs>)`: increments the call count, adds the
//!   duration and records the current Unix timestamp as `last_call_at`.
//!
//! ## Limits
//!
//! - A clock before the Unix epoch records `0`.

impl Struct {
	/// Record a successful function call
	pub fn RecordCall(&mut self, time_us:u64) {
		self.call_count += 1;

		self.total_time_us += time_us;

		self.last_call_at = Some(
			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),
		);
	}

}

use super::Struct;
