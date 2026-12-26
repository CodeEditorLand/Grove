//! # Common::Test::TestVersion: the version constant is a dotted version string

/// The version constant is a dotted version string.
#[test]
fn Fn() {

	assert!(!Version::Const.is_empty());

	assert!(Version::Const.contains('.'));
}

use super::super::*;
