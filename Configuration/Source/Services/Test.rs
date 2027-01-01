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

/// Asserts a constructed `ServiceConfig` preserves `enabled` and `name`.
#[test]
fn test_service_config() {

	let config = ServiceConfigRow::From_Body(
		String::from("Grove.ServiceConfig/test-service"),

		ServiceConfig { enabled:true, name:"test-service".to_string() },
	);

	assert_eq!(config.Body.name, "test-service");

	assert!(config.Body.enabled);
}

use crate::Services::ServiceConfig::ServiceConfiguration as ServiceConfig;

use crate::Services::ServiceConfig::ServiceConfigRow;
