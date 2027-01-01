//! # CLI::Root: the parser that owns the verb
//!
//! ## Contract
//!
//! - `CLIRootRow`: the clap root parser named `Grove` with one optional
//!   `CLI::Verb::CLIVerbEnum` subcommand.
//! - `MUST` an absent verb yield `None`; `CLI::Run::Fn::Fn` refuses it because
//!   every mode needs a verb (mechanism: `Option` field).
//! - Refuses a global flag table: the parser has no flag fields; flags belong
//!   to the verb that reads them (mechanism: struct shape).
//!
//! ## Limits
//!
//! - Does not validate or dispatch the verb; `CLI::Run::Fn::Fn` owns dispatch.
//! - Does not define the verb set; `CLI::Verb::CLIVerbEnum` owns it.
//! - Nothing at this level: declaration file.
//!
//! Because: clap derives a parser from a struct while the verbs are an enum;
//! this struct is the single carrier of that enum.

/// The root parser: the program name and its one optional verb.
#[derive(Parser, Debug, Clone)]
#[command(
	name = "Grove",
	version = crate::CLI::Version::Identity,
	about = "Grove: the Rust/WASM extension host for VS Code"
)]
pub struct CLIRootRow {
	/// The verb to run, or none when the binary was started bare.
	#[command(subcommand)]
	pub Verb: Option<crate::CLI::Verb::CLIVerbEnum>,
}

use clap::Parser;
