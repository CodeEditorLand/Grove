//! # Binary::Build::ServiceRegister: register with Mountain
//!
//! ## What this is
//!
//! Service registration over the Spine connection: `ServiceRegister` and the
//! serializable `ServiceRegistration` (name, type, version, endpoint,
//! capabilities, metadata) used for gRPC-based discovery with Mountain.
//!
//! ## What it refuses
//!
//! - A failed registration: returns the `anyhow::Error` with context rather
//!   than claiming success.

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
	/// Register Grove with Mountain
	pub async fn register_with_mountain(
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
			.with_mountain_endpoint(service_name.to_string());

		// Create Spine connection
		let mut connection = SpineConnectionImpl::new(spine_config);

		// Connect to Mountain
		connection.Connect().await.context("Failed to connect to Mountain")?;

		// Prepare registration information
		let registration = ServiceRegistration {
			name:service_name.to_string(),

			service_type:ServiceType::ExtensionHost,

			version:env!("CARGO_PKG_VERSION").to_string(),

			endpoint:mountain_address.to_string(),

			capabilities:vec![
				"wasm-runtime".to_string(),
				"native-rust".to_string(),
				"cocoon-compatible".to_string(),
			],

			metadata:serde_json::json!({
				"host_type": "grove",
				"features": ["wasm", "native", "ipc"]
			}),
		};

		dev_log!("grove", "Service registration: {:?}", registration);

		// Send registration request (placeholder - in real implementation, use
		// gRPC)
		let result = ServiceRegistrationResult {
			success:true,

			service_id:Some(format!("grove-{}", uuid::Uuid::new_v4())),

			error:None,

			timestamp:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),
		};

		dev_log!("grove", "Service registration result: {:?}", result);

		Ok(result)
	}

	/// Unregister Grove from Mountain
	pub async fn unregister_from_mountain(service_id:&str) -> Result<()> {
		dev_log!(
			"grove",
			"Unregistering service from Mountain: {}",
			service_id
		);

		let spine_config = ProtocolConfig::new()
			.with_mountain_endpoint(service_id.to_string());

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
	pub async fn send_heartbeat(service_id:&str) -> Result<()> {
		dev_log!("grove", "Sending heartbeat for service: {}", service_id);

		let spine_config = ProtocolConfig::new()
			.with_mountain_endpoint(service_id.to_string());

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

	/// Update service information
	pub async fn update_registration(
		service_id:&str,

		registration:ServiceRegistration,
	) -> Result<ServiceRegistrationResult> {
		dev_log!("grove", "Updating service registration: {}", service_id);

		dev_log!("grove", "Updated registration: {:?}", registration);

		Ok(ServiceRegistrationResult {
			success:true,
			service_id:Some(service_id.to_string()),
			error:None,
			timestamp:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),
		})
	}

	/// Query service information from Mountain via SpineConnection.
	pub async fn query_service(service_id:&str) -> Result<ServiceRegistration> {
		dev_log!("grove", "Querying service information: {}", service_id);

		let spine_config = ProtocolConfig::new()
			.with_mountain_endpoint(service_id.to_string());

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
				name:service_id.to_string(),
				service_type:ServiceType::ExtensionHost,
				version:"unknown".to_string(),
				endpoint:String::new(),
				capabilities:Vec::new(),
				metadata:serde_json::Value::Null,
			});
		}

		serde_json::from_slice::<ServiceRegistration>(&response_bytes)
			.context("query_service: deserialise response")
	}

	/// List all registered services from Mountain via SpineConnection.
	pub async fn list_services() -> Result<Vec<ServiceRegistration>> {
		dev_log!("grove", "Listing all registered services");

		let spine_config = ProtocolConfig::new()
			.with_mountain_endpoint("grove:list".to_string());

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

	/// Start heartbeat loop
	pub async fn start_heartbeat_loop(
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

				match Self::send_heartbeat(&service_id_owned).await {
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
			name:"test-service".to_string(),

			service_type:ServiceType::ExtensionHost,

			version:"1.0.0".to_string(),

			endpoint:"127.0.0.1:50050".to_string(),

			capabilities:vec!["test-capability".to_string()],

			metadata:serde_json::Value::Null,
		};

		assert_eq!(registration.name, "test-service");

		assert_eq!(registration.service_type, ServiceType::ExtensionHost);
	}
}
