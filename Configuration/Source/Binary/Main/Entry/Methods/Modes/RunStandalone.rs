//! # Binary::Main::Entry::Methods::Modes::RunStandalone: Run in standalone mode
//!
//! ## Contract
//!
//! - Run in standalone mode.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl MainEntryRow {

	/// Run in standalone mode
	pub(in crate::Binary::Main::Entry) async fn RunStandalone(
		args:CLIArgs,
	) -> Result<()> {
		dev_log!("grove", "Starting Grove in standalone mode");

		// Create transport
		let transport = Self::CreateTransport(&args).await?;

		// Create extension host from the CLI-supplied limits. The runtime built
		// inside is the one the host runs, so --memory-limit-mb,
		// --max-execution-time and --wasi are live.
		let host = RuntimeBuild::BuildHostWithDefaults(
			transport,

			args.wasi,

			args.memory_limit_mb,

			args.max_execution_time_ms,
		)
		.await
		.context("Failed to create extension host")?;

		// Load and activate extension if specified
		match args.Extension {
			Some(extension_path) => {
				host.LoadExtension(&PathBuf::from(extension_path)).await?;

				let report = host.ActivateAll().await?;

				if !ActivationReport::IsComplete::Fn(&report) {
					for failure in &report.failed {
						dev_log!(
							"extensions",

							"error: extension failed to activate: {}: {:#}",

							failure.extension_id,

							failure.error
						);
					}

					let ids:Vec<&str> = report
						.failed
						.iter()
						.map(|failure| failure.extension_id.as_str())
						.collect();

					return Err(anyhow::anyhow!(
						"{} of {} extension(s) failed to activate: {}",

						report.failed.len(),

						ActivationReport::Attempted::Fn(&report),

						ids.join(", ")
					));
				}

				dev_log!(
					"extensions",

					"Activated {} extension(s)",

					report.activated.len()
				);
			},

			None => {
				dev_log!(
					"grove",

					"No extension specified, running in daemon mode"
				);
			},
		}

		// Keep running until interrupted
		Self::WaitForShutdown().await;

		// Shutdown host
		host.shutdown().await?;

		Ok(())
	}
}

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};

use crate::{
	Binary::{
		Build::RuntimeBuild::BuildRuntimeBuild as RuntimeBuild,
		Main::{CLIArgs::CLIArgument as CLIArgs, Entry::MainEntryRow},
	},
	Host::Runtime::Activation::Event::ActivationReport,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
