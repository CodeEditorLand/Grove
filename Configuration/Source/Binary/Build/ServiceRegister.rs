//! # Binary::Build::ServiceRegister: register with Mountain
//!
//! ## Contract
//!
//! - `RegisterWithMountain(<Name>, <Address>, <AutoReconnect>) ->
//!   Result<ServiceRegistrationResult>`: connects to `<Address>` and sends
//!   `grove:registerService` with the registration payload; deserializes the
//!   reply, refusing an empty reply.
//! - `UnregisterFromMountain(<Id>) -> Result<()>` and `SendHeartbeat(<Id>) ->
//!   Result<()>`: connect and send `grove:unregisterService` /
//!   `grove:heartbeat` requests.
//! - `QueryService(<Id>) -> Result<ServiceRegistration>`: sends
//!   `grove:getServiceInfo` and deserializes the response; an empty response
//!   yields a placeholder registration.
//! - `ListServices() -> Result<Vec<ServiceRegistration>>`: sends
//!   `grove:getAllServices`; an empty response yields an empty list.
//! - `UpdateRegistration(<Id>, <Registration>) ->
//!   Result<ServiceRegistrationResult>`: sends `grove:updateService` with the
//!   service id and registration and deserializes the reply.
//! - `StartHeartbeatLoop(<Id>, <IntervalSeconds>) -> Result<()>`: spawns a
//!   background loop that sends a heartbeat every interval and logs failures.
//! - Refuses a connection, serialization, request or deserialization failure
//!   when the call returns `Err` (mechanism: `Result` with `anyhow` context).
//!
//! ## Limits
//!
//! - `AutoReconnect` is accepted but unused; a dropped connection is not
//!   re-established.
//! - Does not retry or stop the heartbeat loop; a failed heartbeat is only
//!   logged.
//! - The `grove:*` requests need a Mountain handler; an empty reply is refused
//!   by `RegisterWithMountain` and `UpdateRegistration`.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::{
	Protocol::{ProtocolConfig, SpineConnection::SpineConnectionImpl},
	dev_log,
};

/// Service register for managing Grove's registration with Mountain
pub struct ServiceRegister;

/// Service registration information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceRegistration {
	/// Service name
	pub name:String,

	/// Service type
	pub service_type:ServiceType,

	/// Service version
	pub version:String,

	/// Service endpoint
	pub endpoint:String,

	/// Service capabilities
	pub capabilities:Vec<String>,

	/// Metadata
	pub metadata:serde_json::Value,
}

/// Service type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ServiceType {
	/// Extension host service
	ExtensionHost = 0,

	/// Configuration service
	Configuration = 1,

	/// Logging service
	Logging = 2,

	/// Custom service
	Custom = 99,
}

/// Service registration result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceRegistrationResult {
	/// Registration success
	pub success:bool,

	/// Service ID assigned by Mountain
	pub service_id:Option<String>,

	/// Error message if registration failed
	pub error:Option<String>,

	/// Timestamp
	pub timestamp:u64,
}

impl ServiceRegister {
	/// Register Grove with Mountain: connect to `mountain_address`, send
	/// `grove:registerService` and deserialize the reply.
	pub async fn RegisterWithMountain(
		service_name:&str,

		mountain_address:&str,

		auto_reconnect:bool,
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
			capabilities:vec![
				"wasm-runtime".to_string(),
				"native-rust".to_string(),
				"cocoon-compatible".to_string(),
			],

			endpoint:mountain_address.to_string(),

			metadata:serde_json::json!({
				"features": ["wasm", "native", "ipc"],
				"host_type": "grove",
				"auto_reconnect": auto_reconnect
			}),

			name:service_name.to_string(),

			service_type:ServiceType::ExtensionHost,

			version:env!("CARGO_PKG_VERSION").to_string(),
		};

		dev_log!("grove", "Service registration: {:?}", registration);

		let payload = serde_json::to_vec(&registration)
			.context("Failed to serialize registration payload")?;

		let response = connection
			.SendRequest("grove:registerService", payload)
			.await
			.context("Failed to send registration request")?;

		if response.is_empty() {
			return Err(anyhow::anyhow!(
				"Mountain returned no registration result for '{}'",
				service_name
			));
		}

		let result:ServiceRegistrationResult =
			serde_json::from_slice(&response)
				.context("Failed to deserialize registration result")?;

		dev_log!("grove", "Service registration result: {:?}", result);

		Ok(result)
	}

	/// Unregister Grove from Mountain
	pub async fn UnregisterFromMountain(service_id:&str) -> Result<()> {
		dev_log!(
			"grove",
			"Unregistering service from Mountain: {}",
			service_id
		);

		let spine_config =
			ProtocolConfig::new().WithMountainEndpoint(service_id.to_string());

		let mut connection = SpineConnectionImpl::new(spine_config);

		connection.Connect().await.context("Failed to connect to Mountain")?;

		let payload =
			serde_json::to_vec(&serde_json::json!({ "serviceId": service_id }))
				.context("Failed to serialize unregister payload")?;

		connection
			.SendRequest("grove:unregisterService", payload)
			.await
			.context("Failed to send unregister request")?;

		Ok(())
	}

	/// Heartbeat to keep service alive
	pub async fn SendHeartbeat(service_id:&str) -> Result<()> {
		dev_log!("grove", "Sending heartbeat for service: {}", service_id);

		let spine_config =
			ProtocolConfig::new().WithMountainEndpoint(service_id.to_string());

		let mut connection = SpineConnectionImpl::new(spine_config);

		connection.Connect().await.context("Failed to connect to Mountain")?;

		let timestamp = G!(Since(std::time::SystemTime::now()));

		let payload = serde_json::to_vec(
			&serde_json::json!({ "serviceId": service_id, "timestamp": timestamp }),
		)
		.context("Failed to serialize heartbeat payload")?;

		connection
			.SendRequest("grove:heartbeat", payload)
			.await
			.context("Failed to send heartbeat request")?;

		Ok(())
	}

	/// Update service information: connect, send `grove:updateService` with the
	/// service id and registration, and deserialize the reply.
	pub async fn UpdateRegistration(
		service_id:&str,

		registration:ServiceRegistration,
	) -> Result<ServiceRegistrationResult> {
		dev_log!("grove", "Updating service registration: {}", service_id);

		let spine_config = ProtocolConfig::new()
			.WithMountainEndpoint(service_id.to_string());

		let mut connection = SpineConnectionImpl::new(spine_config);

		connection.Connect().await.context("Failed to connect to Mountain")?;

		let payload = serde_json::to_vec(&serde_json::json!({
			"serviceId": service_id,
			"registration": registration
		}))
		.context("Failed to serialize update payload")?;

		let response = connection
			.SendRequest("grove:updateService", payload)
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

	/// Query service information from Mountain via SpineConnection.
	pub async fn QueryService(service_id:&str) -> Result<ServiceRegistration> {
		dev_log!("grove", "Querying service information: {}", service_id);

		let spine_config =
			ProtocolConfig::new().WithMountainEndpoint(service_id.to_string());

		let mut connection = SpineConnectionImpl::new(spine_config);

		connection.Connect().await.context("query_service: connect")?;

		let payload =
			serde_json::to_vec(&serde_json::json!({ "serviceId": service_id }))
				.context("query_service: serialise")?;

		let response_bytes = connection
			.SendRequest("grove:getServiceInfo", payload)
			.await
			.context("query_service: SendRequest")?;

		if response_bytes.is_empty() {
			return Ok(ServiceRegistration {
				capabilities:Vec::new(),
				endpoint:String::new(),
				metadata:serde_json::Value::Null,
				name:service_id.to_string(),
				service_type:ServiceType::ExtensionHost,
				version:"unknown".to_string(),
			});
		}

		serde_json::from_slice::<ServiceRegistration>(&response_bytes)
			.context("query_service: deserialise response")
	}

	/// List all registered services from Mountain via SpineConnection.
	pub async fn ListServices() -> Result<Vec<ServiceRegistration>> {
		dev_log!("grove", "Listing all registered services");

		let spine_config = ProtocolConfig::new()
			.WithMountainEndpoint("grove:list".to_string());

		let mut connection = SpineConnectionImpl::new(spine_config);

		connection.Connect().await.context("list_services: connect")?;

		let payload = serde_json::to_vec(&serde_json::json!({}))
			.context("list_services: serialise")?;

		let response_bytes = connection
			.SendRequest("grove:getAllServices", payload)
			.await
			.context("list_services: SendRequest")?;

		if response_bytes.is_empty() {
			return Ok(Vec::new());
		}

		serde_json::from_slice::<Vec<ServiceRegistration>>(&response_bytes)
			.context("list_services: deserialise response")
	}

	/// Start heartbeat loop in a spawned background task; failures are logged.
	pub async fn StartHeartbeatLoop(
		service_id:&str,

		interval_sec:u64,
	) -> Result<()> {
		dev_log!(
			"grove",
			"Starting heartbeat loop for service: {} (interval: {}s)",
			service_id,
			interval_sec
		);

		let service_id_owned = service_id.to_string();

		tokio::spawn(async move {
			loop {
				tokio::time::sleep(tokio::time::Duration::from_secs(
					interval_sec,
				))
				.await;

				match Self::SendHeartbeat(&service_id_owned).await {
					Err(e) => {
						dev_log!("grove", "warn: heartbeat failed: {}", e);
					},

					Ok(_) => {},
				}
			}
		});

		Ok(())
	}
}

impl Default for ServiceRegister {
	fn default() -> Self { Self }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn test_service_register_default() {
		let register = ServiceRegister::default();

		// Just test that it can be created
		let _ = register;
	}

	#[test]
	fn test_service_type() {
		assert_eq!(ServiceType::ExtensionHost as i32, 0);

		assert_eq!(ServiceType::Configuration as i32, 1);

		assert_eq!(ServiceType::Logging as i32, 2);

		assert_eq!(ServiceType::Custom as i32, 99);
	}

	#[tokio::test]
	async fn test_service_registration_creation() {
		let registration = ServiceRegistration {
			capabilities:vec!["test-capability".to_string()],

			endpoint:"127.0.0.1:50050".to_string(),

			metadata:serde_json::Value::Null,

			name:"test-service".to_string(),

			service_type:ServiceType::ExtensionHost,

			version:"1.0.0".to_string(),
		};

		assert_eq!(registration.name, "test-service");

		assert_eq!(registration.service_type, ServiceType::ExtensionHost);
	}
}
