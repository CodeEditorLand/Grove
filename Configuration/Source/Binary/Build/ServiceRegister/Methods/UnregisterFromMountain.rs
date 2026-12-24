//! # Binary::Build::ServiceRegister::Methods::UnregisterFromMountain: Unregister Grove from Mountain
//!
//! ## Contract
//!
//! - Unregister Grove from Mountain.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Unregister Grove from Mountain
	pub async fn UnregisterFromMountain(service_id:&str) -> Result<()> {
		dev_log!(
			"grove",
			"Unregistering service from Mountain: {}",
			service_id
		);

		let mut connection = SpineConnectionImpl::new(
			ProtocolConfig::new().WithMountainEndpoint(service_id.to_string()),
		);

		connection.Connect().await.context("Failed to connect to Mountain")?;

		connection
			.SendRequest(
				"grove:unregisterService",
				serde_json::to_vec(
					&serde_json::json!({ "serviceId": service_id }),
				)
				.context("Failed to serialize unregister payload")?,
			)
			.await
			.context("Failed to send unregister request")?;

		Ok(())
	}

}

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
