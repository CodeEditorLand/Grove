//! # LibraryGrove::Main: the binary entry point
//!
//! ## Contract
//!
//! - `main() -> anyhow::Result<()>`: brings up the shared telemetry pipe,
//!   parses the PascalCase verb surface with `CLI::Root::Struct::parse` and
//!   dispatches through `CLI::Run::Fn::Fn`.
//! - `MUST` print a dispatch error to standard error and exit non-zero
//!   (mechanism: `match` + `process::exit`).
//! - `MUST NOT` keep a second verb table, mode detection or dispatcher.
//!
//! ## Limits
//!
//! - Nothing beyond process setup: verb parsing and dispatch live in
//!   `CLI::Run::Fn::Fn`.
//!
//! Because: argument parsing and dispatch stay beside the verbs they name.
//!
//! Crate root: `Main` declares the binary entry point only.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[tokio::main]
async fn main() -> anyhow::Result<()> {
	// [Boot] [Telemetry] Bring up shared OTLP telemetry. No-op
	// in release builds and when `Capture=false`.
	Common::Telemetry::Initialize::Fn(Common::Telemetry::Tier::Enum::Grove)
		.await;

	let Parsed = CLI::Root::Struct::parse();

	match CLI::Run::Fn::Fn(Parsed.Verb).await {
		Ok(()) => Ok(()),

		Err(Cause) => {
			let _ = ::std::io::Write::write_fmt(
				&mut ::std::io::stderr(),
				::std::format_args!("Error: {}\n", Cause),
			);

			std::process::exit(1);
		},
	}
}

use clap::Parser;
use LibraryGrove::CLI;
