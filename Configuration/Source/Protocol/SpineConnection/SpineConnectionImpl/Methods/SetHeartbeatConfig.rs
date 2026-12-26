//! # Protocol::SpineConnection::SpineConnectionImpl::Methods::SetHeartbeatConfig: Set the heartbeat configuration
//!
//! ## Contract
//!
//! - Set the heartbeat configuration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
