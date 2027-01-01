//! # Protocol::SpineConnection::SpineConnectionImpl::Methods::New: Create a new Spine connection
//!
//! ## Contract
//!
//! - Create a new Spine connection.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl SpineConnectionSpineConnectionImpl {
	/// Create a new Spine connection
	///
	/// # Arguments
	///
	/// * `config` - Protocol configuration
	///
	/// # Returns
	///
	/// A new SpineConnectionImpl instance
	pub fn new(config: ProtocolConfig) -> Self {
		Self {
			config: Arc::new(RwLock::new(config)),

			heartbeat_config: HeartbeatConfig::default(),

			last_heartbeat: Arc::new(RwLock::new(chrono::Utc::now())),

			metrics: Arc::new(RwLock::new(ConnectionMetricsRow::From_Body(
				String::from("Grove.ConnectionMetrics"),
				ConnectionMetrics::default(),
			))),

			state: Arc::new(RwLock::new(ConnectionState::Disconnected)),

			#[cfg(feature = "websocket")]
			transport: Arc::new(RwLock::new(None)),
		}
	}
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
			SpineConnectionImpl::SpineConnectionSpineConnectionImpl,
		},
	},
	dev_log,
};
