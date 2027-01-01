//! # Transport::Strategy::TransportStats::RecordSent: record a sent message
//!
//! ## Contract
//!
//! - `Struct::RecordSent(<Bytes>, <LatencyUs>)`: increments sent counters and
//!   updates the integer running average latency.
//!
//! ## Limits
//!
//! - Running average only; no histogram.

impl StrategyTransportStats {

	/// Update statistics with a sent message
	pub fn RecordSent(&mut self, bytes:u64, latency_us:u64) {
		self.messages_sent += 1;

		self.bytes_sent += bytes;

		// Update average latency
		if self.messages_sent > 0 {
			self.avg_latency_us =
				(self.avg_latency_us * (self.messages_sent - 1) + latency_us)

					/ self.messages_sent;
		}
	}
}

use super::StrategyTransportStats;
