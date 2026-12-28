//! # Library::Test::TestGroveInfo: metadata reports the crate version

/// Metadata reports the crate version.
#[test]
fn Fn() {

	assert_eq!(Metadata::Struct::new().version(), Version::Const);
}

use super::super::*;
