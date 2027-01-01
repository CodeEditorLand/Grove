//! # Binary::Test::TestBinaryConfigBuilder: the binary config builders

/// The builders set the verbose and debug flags.
#[test]
fn Fn() {
	let config = BinaryConfig::BinaryConfiguration::default()
		.WithVerbose(true)
		.WithDebug(true);

	assert!(config.verbose);

	assert!(config.debug);
}

use super::super::*;
