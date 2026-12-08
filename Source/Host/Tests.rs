//! # Host::Tests: the host configuration tests
//!
//! ## What this is
//!
//! Covers the default host configuration, its builder methods, and the shape of
//! an activation result.
//!
//! ## What it refuses
//!
//! - A test that ships: the module is behind `#[cfg(test)]`, so it compiles only
//!   under test and never enters the binary.

use crate::Host::Activation::Result::ActivationResult;
use crate::Host::Config::HostConfig;

#[test]
fn test_host_config_default() {
	let config = HostConfig::default();

	assert_eq!(config.max_extensions, 100);

	assert_eq!(config.lazy_activation, true);
}

#[test]
fn test_host_config_builder() {
	let config = HostConfig::default()
		.with_max_extensions(50)
		.with_lazy_activation(false);

	assert_eq!(config.max_extensions, 50);

	assert_eq!(config.lazy_activation, false);
}

#[test]
fn test_activation_result() {
	let result = ActivationResult {
		extension_id:"test.ext".to_string(),

		success:true,

		time_ms:100,

		error:None,

		contributes:vec!["command.test".to_string()],
	};

	assert_eq!(result.extension_id, "test.ext");

	assert!(result.success);

	assert_eq!(result.contributes.len(), 1);
}
