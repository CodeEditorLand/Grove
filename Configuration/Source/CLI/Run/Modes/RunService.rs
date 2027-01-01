//! # CLI::Run::Modes::RunService: Run Grove as a service connected to Mountain
//!
//! ## Contract
//!
//! - Run Grove as a service connected to Mountain: register `service_name`
//!   (default `grove-host`) with `mountain_address`; a refused or failed
//!   registration is returned when `auto_reconnect` is false, and retried every
//!   5 seconds until it succeeds when `auto_reconnect` is true.
//! - After registration the assigned service id drives a 30-second heartbeat
//!   loop against `mountain_address`; Ctrl+C stops the heartbeat loop
//!   (`HeartbeatHandle::Stop`, awaited) before unregistering the service and
//!   returning.
//!
//! ## Limits
//!
//! - Registration retry has no attempt cap while `auto_reconnect` is true.
//! - `Stop` waits for an in-flight heartbeat request to finish; it does not
//!   cancel a request already sent to Mountain.

/// Run Grove as a service connected to Mountain.
pub(in crate::CLI::Run) async fn Fn(
	mountain_address:String,

	service_name:Option<String>,

	auto_reconnect:bool,
) -> anyhow::Result<()> {

	crate::dev_log!("grove", "Starting Grove as service...");

	let name = service_name.unwrap_or_else(|| "grove-host".to_string());

	crate::dev_log!("grove", "Service name: {}", name);

	crate::dev_log!("grove", "Mountain address: {}", mountain_address);

	// Register with Mountain. With auto-reconnect a refused or failed
	// registration is retried until Mountain accepts it; without it the
	// refusal is surfaced instead of running unregistered.
	let registration = loop {
		match ServiceRegister::BuildServiceRegister::RegisterWithMountain(
			&name,

			&mountain_address,

			auto_reconnect,
		)
		.await
		{
			Ok(result) if result.success => break result,

			Ok(result) => {
				let message = result
					.error
					.unwrap_or_else(|| "registration refused".to_string());

				if !auto_reconnect {
					anyhow::bail!(
						"Mountain refused registration for '{}': {}",

						name,

						message
					);
				}

				crate::dev_log!(
					"grove",

					"warn: registration refused for '{}' ({}); retrying in 5s",

					name,

					message
				);
			},

			Err(error) => {
				if !auto_reconnect {
					return Err(error);
				}

				crate::dev_log!(
					"grove",

					"warn: registration failed ({}); retrying in 5s",

					error
				);
			},
		}

		tokio::time::sleep(std::time::Duration::from_secs(5)).await;
	};

	let service_id =
		registration.service_id.clone().unwrap_or_else(|| name.clone());

	crate::dev_log!(
		"grove",

		"Registered service '{}' as '{}'",

		name,

		service_id
	);

	let heartbeat = ServiceRegister::BuildServiceRegister::StartHeartbeatLoop(
		&service_id,

		30,

		&mountain_address,
	)
	.await?;

	KeepRunning().await;

	// Stop the heartbeat and wait for its task to exit before unregistering,
	// so no heartbeat can race the unregistration or outlive this function.
	heartbeat.Stop().await;

	G!(ServiceRegister::BuildServiceRegister::UnregisterFromMountain(
		&service_id,

		&mountain_address,
	)
	.await |> Best_Effort(|error| crate::dev_log!(
			"grove",

			"warn: failed to unregister service '{}': {}",

			service_id,

			error
		)));

	Ok(())
}

use std::{path::PathBuf, sync::Arc};

use crate::{
	Binary::{
		Build::{RuntimeBuild, ServiceRegister},
		Main::Entry::{
			Contract::{
				BuildResult::ContractBuildResult as BuildResult,
				ExtensionInfo::ContractExtensionInfoRow as ExtensionInfo,
				ValidationResult::ContractValidationResult as ValidationResult,
			},
			MainEntryRow as Entry,
		},
	},
	CLI::{Run::Modes::KeepRunning::Fn as KeepRunning, Verb::CLIVerbEnum},
	Host::Configuration::Config::ConfigurationConfiguration as HostConfig,
	Transport::{
		Channel::{
			IPCTransport::ChannelIPCTransport as IPCTransport,
			WASMTransport::ChannelWASMTransport as WASMTransportImpl,
			gRPCTransport,
		},
		Strategy::Transport::StrategyTransport as TransportEnum,
	},
	WASM::Engine::Runtime::{
		Contract::WASMConfig::WASMConfiguration as WASMConfig,
		EngineRuntime as WASMRuntime,
	},
};
