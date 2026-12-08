//! # Main::Tests: the CLI argument tests
//!
//! ## What this is
//!
//! Covers the defaults a bare `CliArgs` carries.
//!
//! ## What it refuses
//!
//! - A test that ships: the module is behind `#[cfg(test)]`, so it compiles
//!   only under test and never enters the binary.

use crate::Binary::Main::CliArgs::CliArgs;

#[test]
fn test_cli_args_default() {
	let args = CliArgs::default();

	assert_eq!(args.mode, "standalone");

	assert_eq!(args.transport, "wasm");

	assert!(args.wasi);

	assert_eq!(args.memory_limit_mb, 512);
}
