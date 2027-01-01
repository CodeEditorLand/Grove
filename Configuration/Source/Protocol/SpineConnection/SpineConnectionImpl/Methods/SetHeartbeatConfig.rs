//! # Protocol::SpineConnection::SpineConnectionImpl::Methods::SetHeartbeatConfig: Set the heartbeat configuration
//!
//! ## Contract
//!
//! - Set the heartbeat configuration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl SpineConnectionSpineConnectionImpl {

	/// Set the heartbeat configuration
	pub fn SetHeartbeatConfig(&mut self, config:HeartbeatConfig) {
		self.heartbeat_config = config;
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
