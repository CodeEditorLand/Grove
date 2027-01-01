//! # Transport::Strategy::TransportStats::RecordReceived: record a received message
//!
//! ## Contract
//!
//! - `Struct::RecordReceived(<Bytes>)`: increments the received counters.
//!
//! ## Limits
//!
//! - Counters only.

impl StrategyTransportStats {

	/// Update statistics with a received message
	pub fn RecordReceived(&mut self, bytes:u64) {
		self.messages_received += 1;

		self.bytes_received += bytes;
	}
}

use super::StrategyTransportStats;
