//! # Protocol::SpineConnection::SpineConnectionImpl::Methods::SendRequest: Send a request to the Spine service
//!
//! ## Contract
//!
//! - Send a request to the Spine service.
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
	/// Send a request to the Spine service
	///
	/// Returns `Err` when not connected; otherwise records the request in
	/// `ConnectionMetrics` and returns an empty payload.
	///
	/// # Arguments
	///
	/// * `method` - The method name to call
	/// * `_payload` - The request payload (not transmitted)
	pub async fn SendRequest(
		&self,

		method:&str,

		_payload:Vec<u8>,
	) -> Result<Vec<u8>> {
		if self.GetState().await != ConnectionState::Connected {
			return Err(anyhow::anyhow!("Not connected to Spine"));
		}

		dev_log!("grpc", "Sending request: {}", method);

		let mut metrics = self.metrics.write().await;

		metrics.total_requests += 1;

		metrics.successful_requests += 1;

		Ok(Vec::new())
	}
}
