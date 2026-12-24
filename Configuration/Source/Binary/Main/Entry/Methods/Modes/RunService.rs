//! # Binary::Main::Entry::Methods::Modes::RunService: Run as a service
//!
//! ## Contract
//!
//! - Run as a service.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Run as a service
	pub(in crate::Binary::Main::Entry) async fn RunService(args:CLIArgs) -> Result<()> {
		dev_log!("grove", "Starting Grove as service");

		// Placeholder transport; registration opens its own connection.
		let _transport = Transport::default();

		// Register with Mountain (the `grpc` feature gates the registration
		// path; the former `gRPC` spelling never matched the declared feature)
		#[cfg(feature = "grpc")]
		{
			match crate::Binary::Build::ServiceRegister::Struct::RegisterWithMountain(
				"grove-host",

				&args.mountain_address,

				true, // auto reconnect
			)
			.await
			{
				Ok(_) => dev_log!("grove", "Registered with Mountain"),

				Err(e) => {
					dev_log!(
						"grove",

						"warn: failed to register with Mountain: {}",

						e
					)
				},
			}
		}

		#[cfg(not(feature = "grpc"))]
		{
			dev_log!(
				"grpc",
				"gRPC feature not enabled, skipping Mountain registration"
			);
		}

		// Keep running
		Self::WaitForShutdown().await;

		Ok(())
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
