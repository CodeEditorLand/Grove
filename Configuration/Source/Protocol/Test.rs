//! # Protocol::Test: protocol tests
//!
//! ## Contract
//!
//! - Covers default config, config builders and message type conversion.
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

		assert_eq!(config.mountain_endpoint, DefaultMountainEndpoint());

		assert_eq!(
			config.connection_timeout_ms,

			DefaultConnectionTimeoutMilliseconds
		);
	}

	#[test]
	fn test_protocol_config_builder() {
		let config = ProtocolConfig::default()
			.WithMountainEndpoint("127.0.0.1:60000".to_string())
			.WithConnectionTimeout(10000)
			.WithHeartbeatInterval(60);

		assert_eq!(config.mountain_endpoint, "127.0.0.1:60000");

		assert_eq!(config.connection_timeout_ms, 10000);

		assert_eq!(config.heartbeat_interval_sec, 60);
	}

	#[test]
	fn test_message_type_conversion() {
		assert_eq!(MessageType::Heartbeat.AsU32(), 0);

		assert_eq!(MessageType::FromU32(0), Some(MessageType::Heartbeat));

		assert_eq!(MessageType::FromU32(999), None);
	}

	use crate::Protocol::{
		Constants::{
			DefaultConnectionTimeoutMilliseconds::Const as DefaultConnectionTimeoutMilliseconds,
			DefaultMountainEndpoint::Fn as DefaultMountainEndpoint,
		},
		MessageType::ProtocolMessageType as MessageType,
		ProtocolConfig::ProtocolConfiguration as ProtocolConfig,
	};
}
