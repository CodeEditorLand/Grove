//! # Library::Test::TestVersion: the crate version constant is a dotted version string

use super::super::*;

/// The crate version constant is a dotted version string.
#[test]
fn Fn() {
	assert!(!Version::Const.is_empty());

	assert!(Version::Const.contains('.'));
}
