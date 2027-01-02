//! # Binary::Build::ServiceRegister::Methods::RegisterWithMountain: register Grove with Mountain: connect to `mountain_address`, send `grove:registerService` and deserialize the reply
//!
//! ## Contract
//!
//! - register Grove with Mountain: connect to `mountain_address`, send
//!   `grove:registerService` and deserialize the reply.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl BuildServiceRegister {
	/// Register Grove with Mountain: connect to `mountain_address`, send
	/// `grove:registerService` and deserialize the reply.
	pub async fn RegisterWithMountain(
		service_name: &str,

		mountain_address: &str,

		auto_reconnect: bool,
	) -> Result<ServiceRegistrationResult> {
		dev_log!(
			"grove",
			"Registering service '{}' with Mountain at {}",
			service_name,
			mountain_address
		);

		// Create Spine configuration
		let spine_config = ProtocolConfig::new()
			.WithMountainEndpoint(mountain_address.to_string());

		// Create Spine connection
		let mut connection = SpineConnectionImpl::new(spine_config);

		// Connect to Mountain
		connection.Connect().await.context("Failed to connect to Mountain")?;

		// Prepare registration information
		let registration = ServiceRegistration {
			capabilities: vec![
				"wasm-runtime".to_string(),
				"native-rust".to_string(),
				"cocoon-compatible".to_string(),
			],

			endpoint: mountain_address.to_string(),

			metadata: serde_json::json!({
				"auto_reconnect": auto_reconnect,
				"features": ["wasm", "native", "ipc"],
				"host_type": "grove"
			}),

			name: service_name.to_string(),

			service_type: ServiceType::ExtensionHost,

			version: env!("CARGO_PKG_VERSION").to_string(),
		};

		dev_log!("grove", "Service registration: {:?}", registration);

		let response = connection
			.SendRequest(
				"grove:registerService",
				serde_json::to_vec(&registration)
					.context("Failed to serialize registration payload")?,
			)
			.await
			.context("Failed to send registration request")?;

		if response.is_empty() {
			return Err(anyhow::anyhow!(
				"Mountain returned no registration result for '{}'",
				service_name
			));
		}

		let result: ServiceRegistrationResult =
			serde_json::from_slice(&response)
				.context("Failed to deserialize registration result")?;

		dev_log!("grove", "Service registration result: {:?}", result);

		Ok(result)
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
			ServiceType::ContractServiceType as ServiceType,
		},
	},
	Protocol::{
		ProtocolConfig::ProtocolConfiguration as ProtocolConfig,
		SpineConnection::SpineConnectionImpl::SpineConnectionSpineConnectionImpl as SpineConnectionImpl,
	},
	dev_log,
};
