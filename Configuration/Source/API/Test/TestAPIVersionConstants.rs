//! # API::Test::TestAPIVersionConstants: the API version constants are non-empty

/// The API version constants are non-empty.
#[test]
fn Fn() {

	assert!(!VSCodeAPIVersion::Const.is_empty());

	assert!(!MinVSCodeAPIVersion::Const.is_empty());

	assert!(!MaxVSCodeAPIVersion::Const.is_empty());
}

use super::super::*;
