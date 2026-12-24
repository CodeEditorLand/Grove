//! # Protocol::SpineConnection::SpineConnectionImpl::Methods::Connect: Marks the connection as connected to Spine and logs; no channel is
//!
//! ## Contract
//!
//! - Marks the connection as connected to Spine and logs; no channel is.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Protocol::SpineConnection::SpineConnectionImpl::Struct;

use std::sync::Arc;

use anyhow::Result;
use tokio::sync::RwLock;

use crate::{Protocol::ProtocolConfig::Struct as ProtocolConfig, dev_log};

use crate::Protocol::SpineConnection::{
	ConnectionMetrics::Struct as ConnectionMetrics,
	ConnectionState::Enum as ConnectionState,
	HeartbeatConfig::Struct as HeartbeatConfig,
};

impl Struct {
	/// Marks the connection as connected to Spine and logs; no channel is
	/// opened.
	pub async fn Connect(&mut self) -> Result<()> {
		let guard = self.config.read().await;

		let url = guard.mountain_endpoint.clone();

		drop(guard);

		dev_log!("grpc", "Connecting to Spine at: {}", url);

		*self.state.write().await = ConnectionState::Connecting;
		*self.state.write().await = ConnectionState::Connected;
		*self.last_heartbeat.write().await = chrono::Utc::now();
		dev_log!("grpc", "Successfully connected to Spine");

		Ok(())
	}
}
