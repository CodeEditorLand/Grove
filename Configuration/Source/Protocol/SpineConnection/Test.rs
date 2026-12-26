//! # Protocol::SpineConnection::Test: Spine connection tests
//!
//! ## Contract
//!
//! - Covers connection state equality, heartbeat defaults and connection
//!   creation.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here opens a network connection.

#[cfg(test)]
mod Test {
	#[test]
	fn test_connection_state() {
		assert_eq!(ConnectionState::Connected, ConnectionState::Connected);
	}

	#[test]
	fn test_heartbeat_config_default() {
		let config = HeartbeatConfig::default();

		assert_eq!(config.interval_seconds, 30);

		assert!(config.enabled);
	}

	#[tokio::test]
	async fn test_spine_connection_creation() {
		assert_eq!(
			SpineConnectionImpl::new(ProtocolConfig {
				mountain_endpoint:"http://127.0.0.1:50051".to_string(),
				..Default::default()
			})
			.GetState()
			.await,

			ConnectionState::Disconnected
		);
	}

	use crate::Protocol::{
		ProtocolConfig::Struct as ProtocolConfig,
		SpineConnection::{
			ConnectionState::Enum as ConnectionState,
			HeartbeatConfig::Struct as HeartbeatConfig,
			SpineConnectionImpl::Struct as SpineConnectionImpl,
		},
	};
}
