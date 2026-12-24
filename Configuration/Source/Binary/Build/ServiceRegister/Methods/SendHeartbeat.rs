//! # Binary::Build::ServiceRegister::Methods::SendHeartbeat: Heartbeat to keep service alive
//!
//! ## Contract
//!
//! - Heartbeat to keep service alive.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Binary::Build::ServiceRegister::Struct;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::{
	Protocol::{
		ProtocolConfig::Struct as ProtocolConfig,
		SpineConnection::SpineConnectionImpl::Struct as SpineConnectionImpl,
	},
	dev_log,
};

impl Struct {
	/// Heartbeat to keep service alive
	pub async fn SendHeartbeat(service_id:&str) -> Result<()> {
		dev_log!("grove", "Sending heartbeat for service: {}", service_id);

		let mut connection = SpineConnectionImpl::new(
			ProtocolConfig::new().WithMountainEndpoint(service_id.to_string()),
		);

		connection.Connect().await.context("Failed to connect to Mountain")?;

		connection
			.SendRequest("grove:heartbeat", serde_json::to_vec(
			&serde_json::json!({ "serviceId": service_id, "timestamp": G!(Since(std::time::SystemTime::now())) }),
		)
		.context("Failed to serialize heartbeat payload")?)
			.await
			.context("Failed to send heartbeat request")?;

		Ok(())
	}

	/// Update service information: connect, send `grove:updateService` with the
}
