//! # Transport::TransportConfig::WithMaximumRetries: set the retry count
//!
//! ## Contract
//!
//! - `Struct::WithMaximumRetries(<MaximumRetries>) -> Self`: sets
//!   `MaximumRetries` and returns `self`.
//!
//! ## Limits
//!
//! - Does not validate the retry count.

impl TransportConfiguration {
	/// Sets the maximum number of retries.
	pub fn WithMaximumRetries(mut self, MaximumRetries: u32) -> Self {
		self.MaximumRetries = MaximumRetries;

		self
	}
}

use super::TransportConfiguration;
