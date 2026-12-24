//! # API::Test::TestApiVersionConstants: the API version constants are non-empty

use super::super::*;

/// The API version constants are non-empty.
#[test]
fn Fn() {
	assert!(!VSCodeAPIVersion::Const.is_empty());

	assert!(!MinVSCodeAPIVersion::Const.is_empty());

	assert!(!MaxVSCodeAPIVersion::Const.is_empty());
}
