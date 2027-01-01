//! # Binary::Main::Entry::Methods::Transport::WaitForShutdown: Wait for shutdown signal
//!
//! ## Contract
//!
//! - Wait for the Ctrl+C shutdown signal; a listener failure is logged and
//!   swallowed rather than panicking.
//!
//! ## Limits
//!
//! - Waits only for Ctrl+C; no other shutdown signal is observed.

impl MainEntryRow {

	/// Wait for shutdown signal
	pub(in crate::Binary::Main::Entry) async fn WaitForShutdown() {
		dev_log!("lifecycle", "Grove is running. Press Ctrl+C to stop.");

		match tokio::signal::ctrl_c().await {
			Ok(()) => {
				dev_log!("lifecycle", "Shutdown signal received");
			},

			Err(error) => {
				dev_log!(
					"lifecycle",

					"Failed to listen for the shutdown signal: {}",

					error
				);
			},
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
