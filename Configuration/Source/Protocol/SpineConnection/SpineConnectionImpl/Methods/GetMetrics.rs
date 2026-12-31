//! # Protocol::SpineConnection::SpineConnectionImpl::Methods::GetMetrics: Get the connection metrics
//!
//! ## Contract
//!
//! - Get the connection metrics.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl SpineConnectionSpineConnectionImpl {
	/// Get the connection metrics
	pub async fn GetMetrics(&self) -> ConnectionMetrics {
		self.metrics.read().await.clone()
	}
}

use std::sync::Arc;

use anyhow::Result;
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
