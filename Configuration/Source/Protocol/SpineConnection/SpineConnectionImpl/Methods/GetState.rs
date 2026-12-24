//! # Protocol::SpineConnection::SpineConnectionImpl::Methods::GetState: Get the current connection state
//!
//! ## Contract
//!
//! - Get the current connection state.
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
	/// Get the current connection state
	pub async fn GetState(&self) -> ConnectionState {
		*self.state.read().await
	}
}
