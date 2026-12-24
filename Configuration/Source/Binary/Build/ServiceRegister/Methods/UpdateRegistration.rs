//! # Binary::Build::ServiceRegister::Methods::UpdateRegistration: Update service information: connect, send `grove:updateService` with the
//!
//! ## Contract
//!
//! - Update service information: connect, send `grove:updateService` with the.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Update service information: connect, send `grove:updateService` with the
	/// service id and registration, and deserialize the reply.
	pub async fn UpdateRegistration(
		service_id:&str,

		registration:ServiceRegistration,
	) -> Result<ServiceRegistrationResult> {
		dev_log!("grove", "Updating service registration: {}", service_id);

		let mut connection = SpineConnectionImpl::new(
			ProtocolConfig::new().WithMountainEndpoint(service_id.to_string()),
		);

		connection.Connect().await.context("Failed to connect to Mountain")?;

		let response = connection
			.SendRequest(
				"grove:updateService",
				serde_json::to_vec(&serde_json::json!({
					"registration": registration,
					"serviceId": service_id
				}))
				.context("Failed to serialize update payload")?,
			)
			.await
			.context("Failed to send update request")?;

		if response.is_empty() {
			return Err(anyhow::anyhow!(
				"Mountain returned no update result for '{}'",
				service_id
			));
		}

		serde_json::from_slice(&response)
			.context("Failed to deserialize update result")
	}

}

use crate::Binary::Build::ServiceRegister::Struct;

use crate::Binary::Build::ServiceRegister::Contract::ServiceRegistration::Struct as ServiceRegistration;
use crate::Binary::Build::ServiceRegister::Contract::ServiceRegistrationResult::Struct as ServiceRegistrationResult;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::{
	Protocol::{
		ProtocolConfig::Struct as ProtocolConfig,
		SpineConnection::SpineConnectionImpl::Struct as SpineConnectionImpl,
	},
	dev_log,
};
