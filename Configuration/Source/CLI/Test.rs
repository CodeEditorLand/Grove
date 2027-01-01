//! # LibraryGrove::CLI::Test: command-line parsing tests
//!
//! ## Contract
//!
//! - `Test::test_standalone_parses`: `Grove Standalone --Extension <path>
//!   --Transport wasm` parses with the declared defaults for the addresses and
//!   limits.
//! - `Test::test_validate_parses`: `Grove Validate --ManifestPath <path>`
//!   parses with `Detailed == false`.
//! - `Test::test_common_flags_parse`: `Grove List --Verbose --Verbose
//!   --LogFormat json` parses the repeatable verbosity and the log format.
//! - `Test::test_lowercase_verb_is_refused`: a lowercase verb spelling fails
//!   the parse.
//! - `MUST` compile only under `#[cfg(test)]` and never enter the binary.
//! - Refuses an unexpected parsed variant by panicking (mechanism: `match` arm
//!   calling `panic!`).
//!
//! ## Limits
//!
//! - Parses only; it dispatches no verb.
//!
//! Test harness: all parser cases share one `#[cfg(test)]` module.

#[cfg(test)]
mod Test {
	/// `Standalone` parses its flags with the declared defaults.
	#[test]
	fn test_standalone_parses() {
		let Parsed = Root::CLIRootRow::try_parse_from([
			"Grove",

			"Standalone",

			"--Extension",

			"/tmp/ext",

			"--Transport",

			"wasm",
		])
		.expect("Standalone must parse");

		match Parsed.Verb {
			Some(CLIVerbEnum::Standalone {
				Extension,
				Transport,
				gRPCAddress,
				MemoryLimitMb,
				MaxExecutionTimeMs,
				..
			}) => {
				assert_eq!(Extension, Some(PathBuf::from("/tmp/ext")));

				assert_eq!(Transport, "wasm");

				assert_eq!(gRPCAddress, "127.0.0.1:50051");

				assert_eq!(MemoryLimitMb, 512);

				assert_eq!(MaxExecutionTimeMs, 30000);
			},

			_ => panic!("expected Standalone"),
		}
	}

	/// `Validate` parses the manifest path.
	#[test]
	fn test_validate_parses() {
		let Parsed = Root::CLIRootRow::try_parse_from([
			"Grove",

			"Validate",

			"--ManifestPath",

			"/tmp/package.json",
		])
		.expect("Validate must parse");

		match Parsed.Verb {
			Some(CLIVerbEnum::Validate { ManifestPath, Detailed, .. }) => {
				assert_eq!(ManifestPath, PathBuf::from("/tmp/package.json"));

				assert!(!Detailed);
			},

			_ => panic!("expected Validate"),
		}
	}

	/// The common flags parse on every verb.
	#[test]
	fn test_common_flags_parse() {
		let Parsed = Root::CLIRootRow::try_parse_from([
			"Grove",

			"List",

			"--Verbose",

			"--Verbose",

			"--LogFormat",

			"json",
		])
		.expect("List must parse");

		match Parsed.Verb {
			Some(CLIVerbEnum::List { Common, Detailed }) => {
				assert_eq!(Common.Verbose, 2);

				assert_eq!(Common.LogFormat, "json");

				assert!(!Detailed);
			},

			_ => panic!("expected List"),
		}
	}

	/// A lowercase verb spelling is refused by the parser.
	#[test]
	fn test_lowercase_verb_is_refused() {
		assert!(
			Root::CLIRootRow::try_parse_from(["Grove", "standalone"]).is_err(),

			"a lowercase verb must not parse"
		);
	}

	use std::path::PathBuf;

	use clap::Parser;

	use crate::CLI::{Root, Verb::CLIVerbEnum};
}
