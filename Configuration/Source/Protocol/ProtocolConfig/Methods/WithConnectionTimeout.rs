//! # Protocol::ProtocolConfig::Methods::WithConnectionTimeout: Set connection timeout
//!
//! ## Contract
//!
//! - Set connection timeout.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ProtocolConfiguration {
	/// Set connection timeout
	pub fn WithConnectionTimeout(mut self, timeout_ms: u64) -> Self {
		self.connection_timeout_ms = timeout_ms;

		self
	}
}

use crate::Protocol::ProtocolConfig::ProtocolConfiguration;
