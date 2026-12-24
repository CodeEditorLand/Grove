//! # WASM::Test::TestDefaultConfig: the default config carries the default memory limit

use crate::WASM::{
	Engine::Runtime::Contract::WASMConfig::Struct as WASMConfig,
	Limit::DefaultMemoryLimitMB::Const as DefaultMemoryLimitMB,
};

/// Asserts the default config carries the default memory limit.
#[test]
fn Fn() {
	assert_eq!(
		WASMConfig::default().memory_limit_mb,
		DefaultMemoryLimitMB
	);
}
