//! # Protocol::SpineConnection::SpineConnectionImpl::Methods::GetMetrics: Get the connection metrics
//!
//! ## Contract
//!
//! - Get the connection metrics.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
		ProtocolConfig::Struct as ProtocolConfig,
		SpineConnection::{
			ConnectionMetrics::Struct as ConnectionMetrics,
			ConnectionState::Enum as ConnectionState,
			HeartbeatConfig::Struct as HeartbeatConfig,
			SpineConnectionImpl::Struct,
		},
	},
	dev_log,
};
