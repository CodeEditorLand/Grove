//! # Protocol::SpineConnection::SpineConnectionImpl::Methods::Disconnect: Disconnect from the Spine service
//!
//! ## Contract
//!
//! - Disconnect from the Spine service.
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
	/// Disconnect from the Spine service
	pub async fn Disconnect(&mut self) -> Result<()> {
		dev_log!("grpc", "Disconnecting from Spine");

		*self.state.write().await = ConnectionState::Disconnected;
		dev_log!("grpc", "Successfully disconnected from Spine");

		Ok(())
	}
}
