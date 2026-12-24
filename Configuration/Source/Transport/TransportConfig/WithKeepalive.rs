//! # Transport::TransportConfig::WithKeepalive: enable or disable keepalive
//!
//! ## Contract
//!
//! - `Struct::WithKeepalive(<Enabled>) -> Self`: sets `KeepaliveEnabled` and
//!   returns `self`.
//!
//! ## Limits
//!
//! - Does not change the keepalive interval.

use super::Struct;

impl Struct {
	/// Enables or disables keepalive.
	pub fn WithKeepalive(mut self, Enabled:bool) -> Self {
		self.KeepaliveEnabled = Enabled;

		self
	}
}
