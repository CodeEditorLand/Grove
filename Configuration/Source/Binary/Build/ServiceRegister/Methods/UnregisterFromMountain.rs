//! # Binary::Build::ServiceRegister::Methods::UnregisterFromMountain: Unregister Grove from Mountain
//!
//! ## Contract
//!
//! - Unregister Grove from Mountain: connect to `mountain_address` and send
//!   `grove:unregisterService` for the service id.
//!
//! ## Limits
//!
//! - Refuses a connection or request failure.

impl BuildServiceRegister {

	/// Unregister Grove from Mountain
	pub async fn UnregisterFromMountain(
		service_id:&str,

		mountain_address:&str,
	) -> Result<()> {
		dev_log!(
			"grove",

			"Unregistering service from Mountain: {}",

			service_id
		);

		let mut connection = SpineConnectionImpl::new(
			ProtocolConfig::new()
				.WithMountainEndpoint(mountain_address.to_string()),
		);

		connection.Connect().await.context("Failed to connect to Mountain")?;

		connection
			.SendRequest(
				"grove:unregisterService",

				serde_json::to_vec(
					&serde_json::json!({ "serviceID": service_id }),
				)
				.context("Failed to serialize unregister payload")?,
			)
			.await
			.context("Failed to send unregister request")?;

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
