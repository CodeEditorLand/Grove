//! # Protocol::SpineConnection::SpineConnectionImpl::Methods::Disconnect: Disconnect from the Spine service
//!
//! ## Contract
//!
//! - Disconnect from the Spine service.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl SpineConnectionSpineConnectionImpl {

	/// Disconnect from the Spine service
	pub async fn Disconnect(&mut self) -> Result<()> {
		dev_log!("grpc", "Disconnecting from Spine");

		#[cfg(feature = "websocket")]
		{
			let Transport = self.transport.write().await.take();

			if let Some(Transport) = Transport {
				let _ = Transport.close().await;
			}
		}

		*self.state.write().await = ConnectionState::Disconnected;
		dev_log!("grpc", "Successfully disconnected from Spine");

		Ok(())
	}
}

use std::sync::Arc;

use anyhow::Result;

use tokio::sync::RwLock;

#[cfg(feature = "websocket")]
use crate::Transport::Strategy::TransportStrategy::StrategyTransportStrategy as TransportStrategy;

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
