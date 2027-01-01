//! # Binary::Build::ServiceRegister::Methods::SendHeartbeat: Heartbeat to keep service alive
//!
//! ## Contract
//!
//! - Heartbeat to keep service alive: connect to `mountain_address` and send
//!   `grove:heartbeat` with the service id and current timestamp.
//!
//! ## Limits
//!
//! - Refuses a connection or request failure.

impl BuildServiceRegister {

	/// Heartbeat to keep service alive
	pub async fn SendHeartbeat(
		service_id:&str,

		mountain_address:&str,
	) -> Result<()> {
		dev_log!("grove", "Sending heartbeat for service: {}", service_id);

		let mut connection = SpineConnectionImpl::new(
			ProtocolConfig::new()
				.WithMountainEndpoint(mountain_address.to_string()),
		);

		connection.Connect().await.context("Failed to connect to Mountain")?;

		connection
			.SendRequest("grove:heartbeat", serde_json::to_vec(
			&serde_json::json!({ "serviceID": service_id, "timestamp": Hosted::Time::Now_Seconds::Fn() }),
		)
		.context("Failed to serialize heartbeat payload")?)
			.await
			.context("Failed to send heartbeat request")?;

		Ok(())
	}
}

use anyhow::{Context, Result};

use serde::{Deserialize, Serialize};

use crate::{
	Binary::Build::ServiceRegister::BuildServiceRegister,
	Protocol::{
		ProtocolConfig::ProtocolConfiguration as ProtocolConfig,
		SpineConnection::SpineConnectionImpl::SpineConnectionSpineConnectionImpl as SpineConnectionImpl,
	},
	dev_log,
};
