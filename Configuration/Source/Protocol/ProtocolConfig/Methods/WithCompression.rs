//! # Protocol::ProtocolConfig::Methods::WithCompression: Enable or disable compression
//!
//! ## Contract
//!
//! - Enable or disable compression.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ProtocolConfiguration {

	/// Enable or disable compression
	pub fn WithCompression(mut self, enable:bool) -> Self {
		self.enable_compression = enable;

		self
	}
}

use crate::Protocol::ProtocolConfig::ProtocolConfiguration;
