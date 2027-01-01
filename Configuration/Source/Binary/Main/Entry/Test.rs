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

		assert!(result.Validate().is_ok());

		assert!(!result.Body.is_valid);

		assert!(!result.Body.errors.is_empty());
	}

	#[test]
	fn test_cli_args_default() {
		let args = CLIArgs::default();

		assert_eq!(args.mode, "standalone");

		assert!(args.wasi);
	}

	#[test]
	fn test_build_result() {
		let result = BuildResultRow::From_Body(
			String::from("/test/output.wasm"),
			BuildResult {
				compile_time_ms: 1000,

				output_path: PathBuf::from("/test/output.wasm"),

				success: true,
			},
		);

		assert!(result.Validate().is_ok());

		assert!(result.Body.success());

		assert_eq!(result.Body.compile_time_ms, 1000);
	}

	/// Asserts an unknown `--Transport` value is refused instead of falling
	/// back to the default transport.
	#[tokio::test]
	async fn test_create_transport_refuses_unknown_transport() {
		let mut args = CLIArgs::default();

		args.transport = "bogus".to_string();

		assert!(Entry::CreateTransport(&args).await.is_err());
	}

	use std::path::PathBuf;

	use crate::Binary::Main::{
		CLIArgs::CLIArgument as CLIArgs,
		Entry::{
			Contract::BuildResult::{
				BuildResultRow,
				ContractBuildResult as BuildResult,
			},
			MainEntryRow as Entry,
		},
	};
}
