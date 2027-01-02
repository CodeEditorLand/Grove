//! # Protocol::Test: protocol tests
//!
//! ## Contract
//!
//! - Covers default config, the endpoint builder and message type conversion.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here opens a network connection.

#[cfg(test)]
mod Test {
	#[test]
	fn test_protocol_config_default() {
		let config = ProtocolConfig::default();

		assert_eq!(config.version, "1.0.0");

		assert_eq!(config.mountain_endpoint, DefaultMountainEndpoint());
	}

	#[test]
	fn test_protocol_config_builder() {
		let config = ProtocolConfig::default()
			.WithMountainEndpoint("127.0.0.1:60000".to_string());

		assert_eq!(config.mountain_endpoint, "127.0.0.1:60000");

		assert_eq!(config.version, "1.0.0");
	}

	#[test]
	fn test_message_type_conversion() {
		assert_eq!(MessageType::Heartbeat.AsU32(), 0);

		assert_eq!(MessageType::FromU32(0), Some(MessageType::Heartbeat));

		assert_eq!(MessageType::FromU32(999), None);
	}

	use crate::Protocol::{
		Constants::DefaultMountainEndpoint::Fn as DefaultMountainEndpoint,
		MessageType::ProtocolMessageType as MessageType,
		ProtocolConfig::ProtocolConfiguration as ProtocolConfig,
	};
}
