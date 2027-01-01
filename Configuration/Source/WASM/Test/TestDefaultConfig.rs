//! # WASM::Test::TestDefaultConfig: the default config carries the default memory limit

/// Asserts the default config carries the default memory limit.
#[test]
fn Fn() {

	assert_eq!(WASMConfig::default().memory_limit_mb, DefaultMemoryLimitMB);
}

use crate::WASM::{
	Engine::Runtime::Contract::WASMConfig::WASMConfiguration as WASMConfig,
	Limit::DefaultMemoryLimitMB::Const as DefaultMemoryLimitMB,
};
