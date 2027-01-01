//! # Binary::Build::ServiceRegister::Methods::ListServices: List all registered services from Mountain via SpineConnection
//!
//! ## Contract
//!
//! - List all registered services from Mountain via SpineConnection: connect to
//!   `mountain_address` and send `grove:getAllServices`; an empty response
//!   yields an empty list.
//!
//! ## Limits
//!
//! - Refuses a connection, serialization, request or deserialization failure.

impl BuildServiceRegister {

	/// List all registered services from Mountain via SpineConnection.
	pub async fn ListServices(
		mountain_address:&str,
	) -> Result<Vec<ServiceRegistration>> {
		dev_log!("grove", "Listing all registered services");

		let mut connection = SpineConnectionImpl::new(
			ProtocolConfig::new()
				.WithMountainEndpoint(mountain_address.to_string()),
		);

		connection.Connect().await.context("list_services: connect")?;

		let response_bytes = connection
			.SendRequest(
				"grove:getAllServices",

				serde_json::to_vec(&serde_json::json!({}))
					.context("list_services: serialise")?,
			)
			.await
			.context("list_services: SendRequest")?;

		if response_bytes.is_empty() {
			return Ok(Vec::new());
		}

		serde_json::from_slice::<Vec<ServiceRegistration>>(&response_bytes)
			.context("list_services: deserialise response")
	}
}

use anyhow::{Context, Result};

use serde::{Deserialize, Serialize};

use crate::{
	Binary::Build::ServiceRegister::{
		Contract::ServiceRegistration::ContractServiceRegistration as ServiceRegistration,
		BuildServiceRegister,
	},
	Protocol::{
		ProtocolConfig::ProtocolConfiguration as ProtocolConfig,
		SpineConnection::SpineConnectionImpl::SpineConnectionSpineConnectionImpl as SpineConnectionImpl,
	},
	dev_log,
};
