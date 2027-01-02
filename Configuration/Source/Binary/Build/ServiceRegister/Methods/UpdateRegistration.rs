//! # Binary::Build::ServiceRegister::Methods::UpdateRegistration: update service information: connect, send `grove:updateService` with the service id and registration, and deserialize the reply
//!
//! ## Contract
//!
//! - Update service information: connect to `mountain_address`, send
//!   `grove:updateService` with the service id and registration, and
//!   deserialize the reply; an empty reply is refused.
//!
//! ## Limits
//!
//! - Refuses a connection, serialization, request or deserialization failure.

impl BuildServiceRegister {
	/// Update service information: connect, send `grove:updateService` with the
	/// service id and registration, and deserialize the reply.
	pub async fn UpdateRegistration(
		service_id: &str,

		mountain_address: &str,

		registration: ServiceRegistration,
	) -> Result<ServiceRegistrationResult> {
		dev_log!("grove", "Updating service registration: {}", service_id);

		let mut connection = SpineConnectionImpl::new(
			ProtocolConfig::new()
				.WithMountainEndpoint(mountain_address.to_string()),
		);

		connection.Connect().await.context("Failed to connect to Mountain")?;

		let response = connection
			.SendRequest(
				"grove:updateService",
				serde_json::to_vec(&serde_json::json!({
					"registration": registration,
					"serviceID": service_id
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

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::{
	Binary::Build::ServiceRegister::{
		BuildServiceRegister,
		Contract::{
			ServiceRegistration::ContractServiceRegistration as ServiceRegistration,
			ServiceRegistrationResult::ContractServiceRegistrationResult as ServiceRegistrationResult,
		},
	},
	Protocol::{
		ProtocolConfig::ProtocolConfiguration as ProtocolConfig,
		SpineConnection::SpineConnectionImpl::SpineConnectionSpineConnectionImpl as SpineConnectionImpl,
	},
	dev_log,
};
