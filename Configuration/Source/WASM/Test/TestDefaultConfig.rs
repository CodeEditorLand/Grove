//! # WASM::Test::TestDefaultConfig: the default config carries the default memory limit

use super::super::*;

/// Asserts the default config carries the default memory limit.
#[test]
fn Fn() {
	assert_eq!(
		Engine::Runtime::WASMConfig::default().memory_limit_mb,
		Limit::DefaultMemoryLimitMB::Const
	);
}
