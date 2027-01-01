//! # Binary::Main::Entry::Methods::Modes::RunValidation: Validate an extension
//!
//! ## Contract
//!
//! - Validate an extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl MainEntryRow {
	/// Validate an extension
	pub(in crate::Binary::Main::Entry) async fn RunValidation(
		args: CLIArgs,
	) -> Result<()> {
		dev_log!("extensions", "Validating extension");

		let path = PathBuf::from(args.Extension.ok_or_else(|| {
			anyhow::anyhow!("Extension path required for validation")
		})?);

		let result = Self::ValidateExtension(&path, false).await?;

		if result.Body.is_valid {
			dev_log!("extensions", "Extension validation passed");

			Ok(())
		} else {
			dev_log!("extensions", "error: extension validation failed");

			Err(anyhow::anyhow!("Validation failed"))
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
