//! # Host::Test::TestHostConfigDefault: the default host configuration values

/// The default host configuration enables 100 extensions and lazy activation.
#[test]
fn Fn() {

	let config = HostConfig::default();

	assert_eq!(config.max_extensions, 100);

	assert_eq!(config.lazy_activation, true);
}

use crate::Host::Configuration::Config::ConfigurationConfiguration as HostConfig;
