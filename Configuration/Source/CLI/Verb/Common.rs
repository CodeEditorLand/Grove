//! # CLI::Verb::Common: the flags every verb carries
//!
//! ## Contract
//!
//! - `VerbCommon`: `Verbose` (a repeatable `-v` count) and `LogFormat` (`plain`
//!   or `json`, default `plain`).
//! - `MUST` write out every long flag explicitly (mechanism: `#[arg(long =
//!   "...")]`; no `rename_all`).
//!
//! ## Limits
//!
//! - Carries no behaviour; `CLI::Run::Fn::Fn` passes the values to
//!   `InitLogging`, which applies `Verbose` as the log level filter and
//!   `LogFormat` as plain or JSON output.
//!
//! Because: the logging flags were global before the parser tree existed; each
//! verb flattens this struct so the root keeps no flag table.

/// The flags every verb carries: verbosity and log format.
#[derive(Args, Debug, Clone)]
pub struct VerbCommon {
	/// Verbosity level (-v, -vv, -vvv)
	#[arg(long = "Verbose", short = 'v', action = clap::ArgAction::Count, alias = "verbose")]
	pub Verbose: u8,

	/// Log format (plain, json)
	#[arg(long = "LogFormat", default_value = "plain", aliases = ["logformat", "log-format"])]
	pub LogFormat: String,
}

use clap::Args;
