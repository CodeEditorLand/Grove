//! # Binary::Test::TestBinaryConfigDefault: the default binary config

/// The default binary config names the host and starts non-verbose.
#[test]
fn Fn() {

	let config = BinaryConfig::BinaryConfiguration::default();

	assert_eq!(config.name, "grove");

	assert!(!config.verbose);
}

use super::super::*;
