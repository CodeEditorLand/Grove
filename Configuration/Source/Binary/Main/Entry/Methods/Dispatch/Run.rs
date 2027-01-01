//! # Binary::Main::Entry::Methods::Dispatch::Run: Main entry point for the Grove binary
//!
//! ## Contract
//!
//! - Main entry point for the Grove binary.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl MainEntryRow {
	/// Main entry point for the Grove binary
	pub async fn run(args: CLIArgs) -> Result<()> {
		dev_log!("lifecycle", "Starting Grove v{}", env!("CARGO_PKG_VERSION"));

		dev_log!("lifecycle", "Mode: {}", args.mode);

		match args.mode.as_str() {
			"standalone" => Self::RunStandalone(args).await,

			"service" => Self::RunService(args).await,

			"validate" => Self::RunValidation(args).await,

			_ => Err(anyhow::anyhow!("Unknown mode: {}", args.mode)),
		}
	}
}

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};

use crate::{
	Binary::{
		Build::RuntimeBuild::BuildRuntimeBuild as RuntimeBuild,
		Main::{CLIArgs::CLIArgument as CLIArgs, Entry::MainEntryRow},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
