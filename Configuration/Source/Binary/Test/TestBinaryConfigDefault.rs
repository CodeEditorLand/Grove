//! # Binary::Test::TestBinaryConfigDefault: the default binary config

use super::super::*;

/// The default binary config names the host and starts non-verbose.
#[test]
fn Fn() {
	let config = BinaryConfig::Struct::default();

	assert_eq!(config.name, "grove");

	assert!(!config.verbose);
}
