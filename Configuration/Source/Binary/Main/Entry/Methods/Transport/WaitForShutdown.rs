//! # Binary::Main::Entry::Methods::Transport::WaitForShutdown: Wait for shutdown signal
//!
//! ## Contract
//!
//! - Wait for shutdown signal.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Wait for shutdown signal
	pub(in crate::Binary::Main::Entry) async fn WaitForShutdown() {
		dev_log!("lifecycle", "Grove is running. Press Ctrl+C to stop.");

		tokio::signal::ctrl_c().await.expect("Failed to listen for ctrl+c");

		dev_log!("lifecycle", "Shutdown signal received");
	}
}

use crate::Binary::Main::Entry::Struct;

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};

use crate::{
	Binary::{
		Build::RuntimeBuild::Struct as RuntimeBuild,
		Main::CLIArgs::Struct as CLIArgs,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
