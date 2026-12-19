//! # Host::Test: the host configuration tests
//!
//! ## Contract
//!
//! - Covers `HostConfig::default`, the `WithMaxExtensions`/`WithLazyActivation`
//!   builders and the shape of `ActivationResult`.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - The tests do not exercise `ActivationConcurrency` clamping or the
//!   runtime.

use crate::Host::{Activation::Result::ActivationResult, Config::HostConfig};

#[test]
fn test_host_config_default() {
	let config = HostConfig::default();

	assert_eq!(config.max_extensions, 100);

	assert_eq!(config.lazy_activation, true);
}

#[test]
fn test_host_config_builder() {
	let config =
		HostConfig::default().WithMaxExtensions(50).WithLazyActivation(false);

	assert_eq!(config.max_extensions, 50);

	assert_eq!(config.lazy_activation, false);
}

#[test]
fn test_activation_result() {
	let result = ActivationResult {
		contributes:vec!["command.test".to_string()],

		error:None,

		extension_id:"test.ext".to_string(),

		success:true,

		time_ms:100,
	};

	assert_eq!(result.extension_id, "test.ext");

	assert!(result.success);

	assert_eq!(result.contributes.len(), 1);
}
