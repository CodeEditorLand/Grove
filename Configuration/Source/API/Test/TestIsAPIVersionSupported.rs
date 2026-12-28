//! # API::Test::TestIsAPIVersionSupported: the supported API version range

/// The supported range is inclusive at 1.80.0 and 1.90.0, and out-of-range or
/// unparsable versions are refused.
#[test]
fn Fn() {

	assert!(IsAPIVersionSupported::Fn("1.85.0"));

	assert!(IsAPIVersionSupported::Fn("1.80.0"));

	assert!(IsAPIVersionSupported::Fn("1.90.0"));

	assert!(!IsAPIVersionSupported::Fn("1.79.0"));

	assert!(!IsAPIVersionSupported::Fn("1.91.0"));

	assert!(!IsAPIVersionSupported::Fn("invalid"));

	assert!(!IsAPIVersionSupported::Fn(""));

	assert!(!IsAPIVersionSupported::Fn("1.85"));
}

use super::super::*;
