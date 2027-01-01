//! # Binary::Build::ServiceRegister::Methods::QueryService: Query service information from Mountain via SpineConnection
//!
//! ## Contract
//!
//! - Query service information from Mountain via SpineConnection: connect to
//!   `mountain_address`, send `grove:getServiceInfo` for the service id and
//!   deserialize the registration; an empty response is refused.
//!
//! ## Limits
//!
//! - Refuses a connection, serialization, request or deserialization failure.

impl BuildServiceRegister {

	/// Query service information from Mountain via SpineConnection.
	pub async fn QueryService(
		service_id:&str,

		mountain_address:&str,
	) -> Result<ServiceRegistration> {
		dev_log!("grove", "Querying service information: {}", service_id);

		let mut connection = SpineConnectionImpl::new(
			ProtocolConfig::new()
				.WithMountainEndpoint(mountain_address.to_string()),
		);

		connection.Connect().await.context("query_service: connect")?;

		let response_bytes = connection
			.SendRequest(
				"grove:getServiceInfo",

				serde_json::to_vec(
					&serde_json::json!({ "serviceID": service_id }),
				)
				.context("query_service: serialise")?,
			)
			.await
			.context("query_service: SendRequest")?;

		if response_bytes.is_empty() {
			return Err(anyhow::anyhow!(
				"grove:getServiceInfo returned an empty reply for service \
				 '{}'",
				service_id
			));
		}

		serde_json::from_slice::<ServiceRegistration>(&response_bytes)
			.context("query_service: deserialise response")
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
