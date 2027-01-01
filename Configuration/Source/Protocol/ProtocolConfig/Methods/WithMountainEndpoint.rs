//! # Protocol::ProtocolConfig::Methods::WithMountainEndpoint: Set mountain endpoint
//!
//! ## Contract
//!
//! - Set mountain endpoint.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ProtocolConfiguration {

	/// Set mountain endpoint
	pub fn WithMountainEndpoint(mut self, endpoint:String) -> Self {
		self.mountain_endpoint = endpoint;

		self
	}
}

use crate::Protocol::ProtocolConfig::ProtocolConfiguration;
