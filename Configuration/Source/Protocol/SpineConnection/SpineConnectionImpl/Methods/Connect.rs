//! # Protocol::SpineConnection::SpineConnectionImpl::Methods::Connect: dials Mountain's Mist WebSocket transport
//!
//! ## Contract
//!
//! - `Connect(&mut self) -> Result<()>`: normalizes the configured endpoint
//!   into a WebSocket URL and dials it through `MistTransport` when the
//!   `websocket` feature is enabled, storing the live transport and moving to
//!   `Connected`. A dial failure moves to `Error` and returns an explicit
//!   error.
//!
//! ## Limits
//!
//! - Without the `websocket` feature the call moves to `Error` and returns an
//!   explicit error naming the missing feature.

impl SpineConnectionSpineConnectionImpl {

	/// Dials Mountain's Mist WebSocket transport at the configured endpoint.
	pub async fn Connect(&mut self) -> Result<()> {
		let endpoint = { self.config.read().await.mountain_endpoint.clone() };

		let url = Self::NormalizeEndpoint(&endpoint);

		if url.is_empty() {
			*self.state.write().await = ConnectionState::Error;

			return Err(anyhow::anyhow!("Spine mountain endpoint is empty"));
		}

		dev_log!("grpc", "Connecting to Spine at: {}", url);

		*self.state.write().await = ConnectionState::Connecting;

		#[cfg(feature = "websocket")]
		{
			let transport = MistTransport::New(url.clone());

			match transport.connect().await {
				Ok(()) => {
					*self.transport.write().await = Some(Arc::new(transport));

					*self.state.write().await = ConnectionState::Connected;

					*self.last_heartbeat.write().await = chrono::Utc::now();

					dev_log!("grpc", "Connected to Spine at {}", url);

					Ok(())
				},

				Err(error) => {
					*self.state.write().await = ConnectionState::Error;

					Err(anyhow::anyhow!(
						"Failed to connect to Spine at {}: {}",

						url,

						error
					))
				},
			}
		}

		#[cfg(not(feature = "websocket"))]
		{
			let _ = url;

			*self.state.write().await = ConnectionState::Error;

			Err(anyhow::anyhow!(
				"Spine transport unavailable: Grove was built without the \
				 `websocket` feature; rebuild with `--features websocket` and \
				 point the Mountain endpoint at its Mist WebSocket server \
				 (ws://127.0.0.1:5051)"
			))
		}
	}
}

use std::sync::Arc;

use anyhow::Result;

use tokio::sync::RwLock;

#[cfg(feature = "websocket")]
use crate::Transport::{
	Channel::MistTransport::websocket::MistTransport,
	Strategy::TransportStrategy::StrategyTransportStrategy as TransportStrategy,
};

use crate::{
	Protocol::{
		ProtocolConfig::ProtocolConfiguration as ProtocolConfig,
		SpineConnection::{
			ConnectionMetrics::SpineConnectionConnectionMetrics as ConnectionMetrics,
			ConnectionState::SpineConnectionConnectionState as ConnectionState,
			HeartbeatConfig::HeartbeatConfiguration as HeartbeatConfig,
			SpineConnectionImpl::SpineConnectionSpineConnectionImpl,
		},
	},
	dev_log,
};
