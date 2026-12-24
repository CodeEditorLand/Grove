//! # Library::Test::TestGroveInfo: metadata reports the crate version

use super::super::*;

/// Metadata reports the crate version.
#[test]
fn Fn() {
	assert_eq!(Metadata::Struct::new().version(), Version::Const);
}
