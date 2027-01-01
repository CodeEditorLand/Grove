//! # Binary::Main::Test: the CLI argument tests
//!
//! ## Contract
//!
//! - `test_cli_args_default`: asserts the default mode is `standalone`,
//!   transport `wasm`, WASI enabled and memory limit 512 MB.
//! - `MUST` compile only as the parent's `#[cfg(test)] mod Test;`.
//!
//! ## Limits
//!
//! - Covers only `CLIArgs::default`; parsing and other defaults are untested
//!   here.

/// Asserts the default `CLIArgs` values.
#[test]
fn test_cli_args_default() {

	let args = CLIArgs::default();

	assert_eq!(args.mode, "standalone");

	assert_eq!(args.transport, "wasm");

	assert!(args.wasi);

	assert_eq!(args.memory_limit_mb, 512);
}

use crate::Binary::Main::CLIArgs::CLIArgument as CLIArgs;
