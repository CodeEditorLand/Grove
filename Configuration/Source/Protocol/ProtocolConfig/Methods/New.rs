//! # Protocol::ProtocolConfig::Methods::New: Create a new protocol configuration
//!
//! ## Contract
//!
//! - Create a new protocol configuration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ProtocolConfiguration {
	/// Create a new protocol configuration
	pub fn new() -> Self {
		Self {
			mountain_endpoint: DefaultMountainEndpoint().to_string(),

			version: SpineProtocolVersion.to_string(),
		}
	}
}

use crate::Protocol::{
	Constants::{
		DefaultMountainEndpoint::Fn as DefaultMountainEndpoint,
		SpineProtocolVersion::Const as SpineProtocolVersion,
	},
	ProtocolConfig::ProtocolConfiguration,
};
