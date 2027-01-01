//! # Binary::Build::ServiceRegister::Test: registration tests
//!
//! ## Contract
//!
//! - Covers register default, service type discriminants, registration record
//!   creation and the heartbeat loop's stop handle (prompt stop and zero
//!   interval refusal).
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here connects to Mountain; the heartbeat tests use a long interval
//!   so the first tick never fires.

#[cfg(test)]
mod Test {
	/// Asserts a started heartbeat loop stops promptly through its handle.
	#[tokio::test]
	async fn test_heartbeat_loop_stops_promptly_through_handle() {
		let Handle = ServiceRegister::StartHeartbeatLoop(
			"test-service",
			3600,
			"ws://127.0.0.1:5051",
		)
		.await
		.expect("heartbeat loop handle");

		tokio::time::timeout(std::time::Duration::from_secs(2), Handle.Stop())
			.await
			.expect("heartbeat stop must complete promptly");
	}

	/// Asserts a zero heartbeat interval is refused instead of spinning.
	#[tokio::test]
	async fn test_heartbeat_loop_refuses_zero_interval() {
		assert!(
			ServiceRegister::StartHeartbeatLoop(
				"test-service",
				0,
				"ws://127.0.0.1:5051",
			)
			.await
			.is_err()
		);
	}

	#[test]
	fn test_service_register_default() {
		// Just test that it can be created
		let _ = ServiceRegister::default();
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
			capabilities: vec!["test-capability".to_string()],

			endpoint: "127.0.0.1:50050".to_string(),

			metadata: serde_json::Value::Null,

			name: "test-service".to_string(),

			service_type: ServiceType::ExtensionHost,

			version: "1.0.0".to_string(),
		};

		assert_eq!(registration.name, "test-service");

		assert_eq!(registration.service_type, ServiceType::ExtensionHost);
	}

	use crate::Binary::Build::ServiceRegister::{
		BuildServiceRegister as ServiceRegister,
		Contract::{
			ServiceRegistration::ContractServiceRegistration as ServiceRegistration,
			ServiceType::ContractServiceType as ServiceType,
		},
	};
}
