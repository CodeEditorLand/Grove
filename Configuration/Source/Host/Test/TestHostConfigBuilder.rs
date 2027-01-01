//! # Host::Test::TestHostConfigBuilder: the host configuration builders

/// The builders set the extension limit and lazy activation flag.
#[test]
fn Fn() {

	let config =
		HostConfig::default().WithMaxExtensions(50).WithLazyActivation(false);

	assert_eq!(config.max_extensions, 50);

	assert_eq!(config.lazy_activation, false);
}

use crate::Host::Configuration::Config::ConfigurationConfiguration as HostConfig;
