//! # Protocol::SpineConnection::SpineConnectionImpl::Methods::SetHeartbeatConfig: Set the heartbeat configuration
//!
//! ## Contract
//!
//! - Set the heartbeat configuration.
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
	/// Set the heartbeat configuration
	pub fn SetHeartbeatConfig(&mut self, config:HeartbeatConfig) {
		self.heartbeat_config = config;
	}
}
