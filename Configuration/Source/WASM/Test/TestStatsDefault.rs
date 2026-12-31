//! # WASM::Test::TestStatsDefault: default stats start at zero

/// Asserts a default `WASMStats` starts with zero modules and instances.
#[test]
fn Fn() {
	let stats = WASMStats::WASMWASMStats::default();

	assert_eq!(stats.modules_loaded, 0);

	assert_eq!(stats.active_instances, 0);
}

use super::super::*;
