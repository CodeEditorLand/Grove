//! # Protocol::SpineConnection::SpineConnectionImpl::Methods::SendRequest: Send a request to the Spine service
//!
//! ## Contract
//!
//! - Send a request to the Spine service and return its serialized reply.
//!
//! ## Limits
//!
//! - Without the `websocket` feature the call records a failed request and
//!   returns an explicit error naming the missing feature.

impl SpineConnectionSpineConnectionImpl {

	/// Send a request to the Spine service
	///
	/// Returns `Err` when not connected; otherwise sends the request over the
	/// live Mist WebSocket transport and returns the serialized reply.
	///
	/// # Arguments
	///
	/// * `method` - The method name to call
	/// * `payload` - The request payload, serialized as the first `params`
	///   entry of the JSON-RPC request
	pub async fn SendRequest(
		&self,

		method:&str,

		payload:Vec<u8>,
	) -> Result<Vec<u8>> {
		if self.GetState().await != ConnectionState::Connected {
			return Err(anyhow::anyhow!("Not connected to Spine"));
		}

		dev_log!("grpc", "Sending request: {}", method);

		self.metrics.write().await.Body.total_requests += 1;

		#[cfg(feature = "websocket")]
		{
			let Transport = self.transport.read().await.clone();

			let Some(Transport) = Transport else {
				self.metrics.write().await.Body.failed_requests += 1;

				return Err(anyhow::anyhow!(
					"Not connected to Spine transport"
				));
			};

			let Params:serde_json::Value =
				match serde_json::from_slice::<serde_json::Value>(&payload) {
					Ok(Value) if Value.is_array() => Value,

					Ok(Value) => serde_json::json!([Value]),

					Err(_) => {
						serde_json::json!([String::from_utf8_lossy(&payload)])
					},
				};

			let Request = serde_json::json!({
				"method": method,
				"params": Params,
			});

			let RequestBytes = serde_json::to_vec(&Request)
				.context("Failed to serialize Spine request")?;

			match Transport.send(&RequestBytes).await {
				Ok(Response) => {
				self.metrics.write().await.Body.successful_requests += 1;

					Ok(Response)
				},

				Err(error) => {
				self.metrics.write().await.Body.failed_requests += 1;

					Err(anyhow::anyhow!(
						"Spine request '{}' failed: {}",

						method,

						error
					))
				},
			}
		}

		#[cfg(not(feature = "websocket"))]
		{
			let _ = (&payload, method);

				self.metrics.write().await.Body.failed_requests += 1;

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

use anyhow::{Context, Result};

use tokio::sync::RwLock;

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

#[cfg(feature = "websocket")]
use crate::Transport::Strategy::TransportStrategy::StrategyTransportStrategy as TransportStrategy;
