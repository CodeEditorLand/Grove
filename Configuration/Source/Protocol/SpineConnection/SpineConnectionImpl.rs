//! # Protocol::SpineConnection::SpineConnectionImpl: Spine connection
//!
//! ## Contract
//!
//! - `Struct`: protocol config, connection state, heartbeat config, last
//!   heartbeat timestamp and metrics.
//! - `Methods::New::new(<Config>) -> Self`: starts `Disconnected` with default
//!   heartbeat config and zeroed metrics.
//! - `Methods::Lifecycle::{Connect, Disconnect}` set the state and log;
//!   `Methods::Accessors::GetState` reads it.
//! - `Methods::SendRequest` refuses a disconnected state and otherwise records
//!   metrics and returns an empty payload.
//!
//! ## Limits
//!
//! - `Connect` performs no network I/O; `SendRequest` does not transmit the
//!   payload.

pub mod Methods;

/// Spine connection implementation
pub struct Struct {

	/// Protocol configuration
	pub(in crate::Protocol::SpineConnection) config:Arc<RwLock<ProtocolConfig>>,

	/// Current connection state
	pub(in crate::Protocol::SpineConnection) state:Arc<RwLock<ConnectionState>>,

	/// Heartbeat configuration
	pub(in crate::Protocol::SpineConnection) heartbeat_config:HeartbeatConfig,

	/// Timestamp of the last heartbeat
	pub(in crate::Protocol::SpineConnection) last_heartbeat:
		Arc<RwLock<chrono::DateTime<chrono::Utc>>>,

	/// Connection metrics
	pub(in crate::Protocol::SpineConnection) metrics:
		Arc<RwLock<ConnectionMetrics>>,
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
		},
	},
	dev_log,
};
