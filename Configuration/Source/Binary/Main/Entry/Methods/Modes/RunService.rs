//! # Binary::Main::Entry::Methods::Modes::RunService: Run as a service
//!
//! ## Contract
//!
//! - `RunService(<Args>) -> Result<()>`: creates the transport from the CLI
//!   arguments, builds the extension host with the CLI limits, registers
//!   `grove-host` with Mountain when the `websocket` feature is enabled, starts
//!   the heartbeat loop for the assigned service id, waits for shutdown,
//!   unregisters the service and shuts the host down.
//!
//! ## Limits
//!
//! - A refused or failed Mountain registration is logged and the service keeps
//!   serving locally; it is not retried by this entry point.
//! - Without the `websocket` feature Mountain registration is skipped.

impl Struct {
	/// Run as a service
	pub(in crate::Binary::Main::Entry) async fn RunService(
		args:CLIArgs,
	) -> Result<()> {
		dev_log!("grove", "Starting Grove as service");

		let transport = Self::CreateTransport(&args).await?;

		let host = RuntimeBuild::BuildHostWithDefaults(
			transport,
			args.wasi,
			args.memory_limit_mb,
			args.max_execution_time_ms,
		)
		.await
		.context("Failed to create extension host")?;

		let mut service_id:Option<String> = None;

		#[cfg(feature = "websocket")]
		{
			match crate::Binary::Build::ServiceRegister::Struct::RegisterWithMountain(
				"grove-host",

				&args.mountain_address,

				true, // auto reconnect
			)
			.await
			{
				Ok(result) if result.success => {
					let id = result

						.service_id

						.unwrap_or_else(|| "grove-host".to_string());

					dev_log!("grove", "Registered with Mountain as '{}'", id);

					if let Err(error) =
						crate::Binary::Build::ServiceRegister::Struct::StartHeartbeatLoop(
							&id,

							30,

							&args.mountain_address,
						)
						.await
					{
						dev_log!(
							"grove",

							"warn: failed to start heartbeat loop: {}",

							error
						);
					}

					service_id = Some(id);
				},

				Ok(result) => {
					dev_log!(
						"grove",

						"warn: Mountain refused registration: {}",

						result

							.error

							.unwrap_or_else(|| "registration refused"
								.to_string())
					);
				},

				Err(e) => {
					dev_log!(
						"grove",

						"warn: failed to register with Mountain: {}",

						e
					);
				},
			}
		}

		#[cfg(not(feature = "websocket"))]
		{
			dev_log!(
				"websocket",
				"websocket feature not enabled, skipping Mountain registration"
			);
		}

		// Keep running until interrupted.
		Self::WaitForShutdown().await;

		#[cfg(feature = "websocket")]
		if let Some(id) = &service_id {
			if let Err(error) =
				crate::Binary::Build::ServiceRegister::Struct::UnregisterFromMountain(
					id,

					&args.mountain_address,
				)
				.await
			{
				dev_log!(
					"grove",

					"warn: failed to unregister from Mountain: {}",

					error
				);
			}
		}

		host.shutdown().await?;

		Ok(())
	}
}

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};

use crate::{
	Binary::{
		Build::RuntimeBuild::Struct as RuntimeBuild,
		Main::{CLIArgs::Struct as CLIArgs, Entry::Struct},
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
