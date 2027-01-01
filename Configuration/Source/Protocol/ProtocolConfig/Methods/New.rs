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
			connection_timeout_ms: DefaultConnectionTimeoutMilliseconds,

			enable_compression: false,

			enable_tls: false,

			heartbeat_interval_sec: DefaultHeartbeatIntervalSeconds,

			message_buffer_size: DefaultMessageBufferSize,

			mountain_endpoint: DefaultMountainEndpoint().to_string(),

			version: SpineProtocolVersion.to_string(),
		}
	}
}

use crate::Protocol::{
	Constants::{
		DefaultConnectionTimeoutMilliseconds::Const as DefaultConnectionTimeoutMilliseconds,
		DefaultHeartbeatIntervalSeconds::Const as DefaultHeartbeatIntervalSeconds,
		DefaultMessageBufferSize::Const as DefaultMessageBufferSize,
		DefaultMountainEndpoint::Fn as DefaultMountainEndpoint,
		SpineProtocolVersion::Const as SpineProtocolVersion,
	},
	ProtocolConfig::ProtocolConfiguration,
};
