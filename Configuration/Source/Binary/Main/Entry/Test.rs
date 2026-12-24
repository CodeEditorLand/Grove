//! # Binary::Main::Entry::Test: entry tests
//!
//! ## Contract
//!
//! - Covers entry default, nonexistent-extension validation, CLI arg defaults
//!   and `BuildResult::success`.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here starts a host or builds a WASM module.

#[cfg(test)]
mod Test {

	#[tokio::test]
	async fn test_entry_default() {
		// Just test that it can be created
		let _ = Entry::default();
	}

	#[tokio::test]
	async fn test_validate_extension_nonexistent() {
		let result = Entry::ValidateExtension(
			&PathBuf::from("/nonexistent/path"),
			false,
		)
		.await
		.unwrap();

		assert!(!result.is_valid);

		assert!(!result.errors.is_empty());
	}

	#[test]
	fn test_cli_args_default() {
		let args = CLIArgs::default();

		assert_eq!(args.mode, "standalone");

		assert!(args.wasi);
	}

	#[test]
	fn test_build_result() {
		let result = BuildResult {
			compile_time_ms:1000,

			output_path:PathBuf::from("/test/output.wasm"),

			success:true,
		};

		assert!(result.success());

		assert_eq!(result.compile_time_ms, 1000);
	}

	use std::path::PathBuf;

	use crate::Binary::Main::{
		CLIArgs::Struct as CLIArgs,
		Entry::{
			Contract::BuildResult::Struct as BuildResult,
			Struct as Entry,
		},
	};
}
