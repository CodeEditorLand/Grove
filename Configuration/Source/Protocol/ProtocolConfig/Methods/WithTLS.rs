//! # Protocol::ProtocolConfig::Methods::WithTLS: Enable or disable TLS
//!
//! ## Contract
//!
//! - Enable or disable TLS.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ProtocolConfiguration {

	/// Enable or disable TLS
	pub fn WithTLS(mut self, enable:bool) -> Self {
		self.enable_tls = enable;

		self
	}
}

use crate::Protocol::ProtocolConfig::ProtocolConfiguration;
