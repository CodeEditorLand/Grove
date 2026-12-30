//! # Binary::Build::RuntimeBuild::Test::TestValidateConfig: validation accepts a default host config and refuses zero extensions

/// Validation accepts a default host config and refuses zero extensions.
#[test]
fn Fn() {

	assert!(Struct::ValidateConfig(&HostConfig::default()).is_ok());

	let mut invalid_config = HostConfig::default();

	invalid_config.max_extensions = 0;

	assert!(Struct::ValidateConfig(&invalid_config).is_err());
}

use super::super::*;

use crate::Host::Configuration::Config::Struct as HostConfig;
