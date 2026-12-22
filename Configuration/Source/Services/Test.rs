//! # Services::Test: the service configuration tests
//!
//! ## Contract
//!
//! - `test_service_config()`: asserts a `ServiceConfig` keeps the `enabled` and
//!   `name` values it was constructed with.
//! - `MUST` compile only under test: the parent declares `mod Test` behind
//!   `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - Does not test validation or defaults; `ServiceConfig` has neither.

use crate::Services::ServiceConfig::Struct as ServiceConfig;

/// Asserts a constructed `ServiceConfig` preserves `enabled` and `name`.
#[test]
fn test_service_config() {

	let config =
		ServiceConfig { enabled:true, name:"test-service".to_string() };

	assert_eq!(config.name, "test-service");

	assert!(config.enabled);
}
