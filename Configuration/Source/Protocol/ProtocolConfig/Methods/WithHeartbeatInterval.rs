//! # Protocol::ProtocolConfig::Methods::WithHeartbeatInterval: Set heartbeat interval
//!
//! ## Contract
//!
//! - Set heartbeat interval.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ProtocolConfiguration {

	/// Set heartbeat interval
	pub fn WithHeartbeatInterval(mut self, interval_sec:u64) -> Self {
		self.heartbeat_interval_sec = interval_sec;

		self
	}
}

use crate::Protocol::ProtocolConfig::ProtocolConfiguration;
