//! # Common::Test::TestNowUnixTimestamp: the Unix timestamp helper returns a positive time

use super::super::*;

/// The Unix timestamp helper returns a positive time.
#[test]
fn Fn() {
	assert!(Utils::NowUnixTimestamp::Fn() > 0);
}
