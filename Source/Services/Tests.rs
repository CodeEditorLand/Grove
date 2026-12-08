//! # Services::Tests: the service configuration tests
//!
//! ## What this is
//!
//! Covers the shape of `ServiceConfig`.
//!
//! ## What it refuses
//!
//! - A test that ships: the module is behind `#[cfg(test)]`, so it compiles
//!   only under test and never enters the binary.

use crate::Services::ServiceConfig::Struct as ServiceConfig;

#[test]
fn test_service_config() {
	let config =
		ServiceConfig { enabled:true, name:"test-service".to_string() };

	assert_eq!(config.name, "test-service");

	assert!(config.enabled);
}
