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

	/// Asserts every configured endpoint shape maps onto its WebSocket URL.
	#[test]
	fn test_normalize_endpoint_maps_schemes() {
		assert_eq!(
			SpineConnectionImpl::NormalizeEndpoint("127.0.0.1:5051"),

			"ws://127.0.0.1:5051"
		);

		assert_eq!(
			SpineConnectionImpl::NormalizeEndpoint(
				"  http://127.0.0.1:50050  "
			),

			"ws://127.0.0.1:50050"
		);

		assert_eq!(
			SpineConnectionImpl::NormalizeEndpoint("https://mountain.test:443"),

			"wss://mountain.test:443"
		);

		assert_eq!(
			SpineConnectionImpl::NormalizeEndpoint("ws://127.0.0.1:5051"),

			"ws://127.0.0.1:5051"
		);

		assert_eq!(
			SpineConnectionImpl::NormalizeEndpoint("wss://mountain.test"),

			"wss://mountain.test"
		);

		assert_eq!(SpineConnectionImpl::NormalizeEndpoint("   "), "");
	}

	/// Asserts a request on a disconnected connection is refused before any
	/// request is counted.
	#[tokio::test]
	async fn test_send_request_refuses_when_disconnected() {
		let Connection = SpineConnectionImpl::new(ProtocolConfig::default());

		assert!(
			Connection
				.SendRequest("grove:heartbeat", b"{}".to_vec())
				.await
				.is_err()
		);

		assert_eq!(Connection.GetMetrics().await.Body.total_requests, 0);
	}

	/// Asserts a build without the `websocket` feature refuses to connect
	/// instead of pretending to be connected.
	#[cfg(not(feature = "websocket"))]
	#[tokio::test]
	async fn test_connect_refuses_without_websocket_feature() {
		let mut Connection =
			SpineConnectionImpl::new(ProtocolConfig::default());

		assert!(Connection.Connect().await.is_err());

		assert_eq!(Connection.GetState().await, ConnectionState::Error);
	}

	use crate::Protocol::{
		ProtocolConfig::ProtocolConfiguration as ProtocolConfig,
		SpineConnection::{
			ConnectionState::SpineConnectionConnectionState as ConnectionState,
			HeartbeatConfig::HeartbeatConfiguration as HeartbeatConfig,
			SpineConnectionImpl::SpineConnectionSpineConnectionImpl as SpineConnectionImpl,
		},
	};
}
