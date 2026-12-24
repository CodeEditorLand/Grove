//! # Binary::Build::ServiceRegister::Methods::ListServices: List all registered services from Mountain via SpineConnection
//!
//! ## Contract
//!
//! - List all registered services from Mountain via SpineConnection.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// List all registered services from Mountain via SpineConnection.
	pub async fn ListServices() -> Result<Vec<ServiceRegistration>> {
		dev_log!("grove", "Listing all registered services");

		let mut connection = SpineConnectionImpl::new(
			ProtocolConfig::new()
				.WithMountainEndpoint("grove:list".to_string()),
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

use crate::Binary::Build::ServiceRegister::Struct;

use crate::Binary::Build::ServiceRegister::Contract::ServiceRegistration::Struct as ServiceRegistration;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::{
	Protocol::{
		ProtocolConfig::Struct as ProtocolConfig,
		SpineConnection::SpineConnectionImpl::Struct as SpineConnectionImpl,
	},
	dev_log,
};
