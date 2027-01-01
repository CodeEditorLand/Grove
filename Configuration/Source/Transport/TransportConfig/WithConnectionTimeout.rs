//! # Transport::TransportConfig::WithConnectionTimeout: set the connect timeout
//!
//! ## Contract
//!
//! - `Struct::WithConnectionTimeout(<Timeout>) -> Self`: sets
//!   `ConnectionTimeout` and returns `self`.
//!
//! ## Limits
//!
//! - Does not validate the timeout.

impl TransportConfiguration {

	/// Sets the connection timeout.
	pub fn WithConnectionTimeout(mut self, Timeout:Duration) -> Self {
		self.ConnectionTimeout = Timeout;

		self
	}
}

use std::time::Duration;

use super::TransportConfiguration;
