//! # Common::Test::TestGenerateID: the ID generator returns distinct hyphenated IDs

use super::super::*;

/// The ID generator returns distinct hyphenated IDs.
#[test]
fn Fn() {
	let id1 = Utils::GenerateID::Fn();

	assert_ne!(id1, Utils::GenerateID::Fn());

	assert!(id1.contains('-'));
}
