//! # Transport::TransportConfig::WithRetryDelay: set the retry delay
//!
//! ## Contract
//!
//! - `Struct::WithRetryDelay(<Delay>) -> Self`: sets `RetryDelay` and returns
//!   `self`.
//!
//! ## Limits
//!
//! - Does not validate the delay.

use std::time::Duration;

use super::Struct;

impl Struct {
	/// Sets the retry delay.
	pub fn WithRetryDelay(mut self, Delay:Duration) -> Self {
		self.RetryDelay = Delay;

		self
	}
}
