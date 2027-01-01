//! # WASM::Test::TestStatsDefault: default stats start at zero

/// Asserts a default `WASMStats` starts with zero modules and instances.
#[test]
fn Fn() {

	let stats = WASMStatsRow::From_Body(
		String::from("Grove.WASMStats"),

		WASMWASMStats::default(),
	);

	assert_eq!(stats.Body.modules_loaded, 0);

	assert_eq!(stats.Body.active_instances, 0);
}

use super::super::*;

use crate::WASM::WASMStats::{WASMStatsRow, WASMWASMStats};
