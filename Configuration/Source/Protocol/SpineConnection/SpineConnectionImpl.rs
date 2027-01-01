//! # Protocol::SpineConnection::SpineConnectionImpl: Spine connection
//!
//! ## Contract
//!
//! - `SpineConnectionSpineConnectionImpl`: protocol config, connection state,
//!   heartbeat config, last heartbeat timestamp and metrics.
//! - `Methods::New::new(<Config>) -> Self`: starts `Disconnected` with default
//!   heartbeat config and zeroed metrics.
//! - `Methods::Connect` normalizes the endpoint, dials it through the Mist
//!   WebSocket transport (when the `websocket` feature is enabled), stores the
//!   live transport and moves to `Connected` only on success; a dial failure
//!   moves to `Error`. `Methods::Disconnect` closes the transport and moves to
//!   `Disconnected`; `Methods::GetState` reads the state.
//! - `Methods::SendRequest` refuses a disconnected state and otherwise sends
//!   `{"method": <method>, "params": [<payload>]}` over the live Mist WebSocket
//!   transport (when the `websocket` feature is enabled) and returns the
//!   serialized reply. `Methods::NormalizeEndpoint` maps a configured endpoint
//!   onto its WebSocket URL.
//!
//! ## Limits
//!
//! - The transport is Mountain's Mist WebSocket JSON-RPC server
//!   (`ws://127.0.0.1:5051` when `TierWebSocket=Mist`). Without the `websocket`
//!   feature `Connect` returns an explicit error instead of pretending to be
//!   connected.

pub mod Methods;

/// Spine connection implementation
pub struct SpineConnectionSpineConnectionImpl {

	/// Protocol configuration
	pub(in crate::Protocol::SpineConnection) config:Arc<RwLock<ProtocolConfig>>,

	/// Current connection state
	pub(in crate::Protocol::SpineConnection) state:Arc<RwLock<ConnectionState>>,

	/// Heartbeat configuration
	pub(in crate::Protocol::SpineConnection) heartbeat_config:HeartbeatConfig,

	/// Timestamp of the last heartbeat
	pub(in crate::Protocol::SpineConnection) last_heartbeat:
		Arc<RwLock<chrono::DateTime<chrono::Utc>>>,

	/// Connection metrics
	pub(in crate::Protocol::SpineConnection) metrics:
	Arc<RwLock<ConnectionMetricsRow>>,

	/// Live Mist WebSocket transport dialed by `Connect`, when the
	/// `websocket` feature is enabled.
	#[cfg(feature = "websocket")]
	pub(in crate::Protocol::SpineConnection) transport:Arc<
		RwLock<
			Option<
				Arc<
					crate::Transport::Channel::MistTransport::websocket::MistTransport,

				>,

			>,

		>,

	>,
}

use std::sync::Arc;

use anyhow::Result;
use tokio::sync::RwLock;

use crate::{
	Protocol::{
		ProtocolConfig::ProtocolConfiguration as ProtocolConfig,
		SpineConnection::{
			ConnectionMetrics::{
				ConnectionMetricsRow,
				SpineConnectionConnectionMetrics as ConnectionMetrics,
			},
			ConnectionState::SpineConnectionConnectionState as ConnectionState,
			HeartbeatConfig::HeartbeatConfiguration as HeartbeatConfig,
		},
	},
	dev_log,
};
