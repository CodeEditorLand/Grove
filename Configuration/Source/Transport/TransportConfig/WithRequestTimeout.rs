//! # Transport::TransportConfig::WithRequestTimeout: set the request timeout
//!
//! ## Contract
//!
//! - `Struct::WithRequestTimeout(<Timeout>) -> Self`: sets `RequestTimeout` and
//!   returns `self`.
//!
//! ## Limits
//!
//! - Does not validate the timeout.

impl TransportConfiguration {
	/// Sets the request timeout.
	pub fn WithRequestTimeout(mut self, Timeout: Duration) -> Self {
		self.RequestTimeout = Timeout;

		self
	}
}

use std::time::Duration;

use super::TransportConfiguration;
