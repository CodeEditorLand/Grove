//! # CLI::Run::Modes::RunService: Run Grove as a service connected to Mountain
//!
//! ## Contract
//!
//! - Run Grove as a service connected to Mountain.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

	// Register with Mountain
	ServiceRegister::Struct::RegisterWithMountain(
		&name,
		&mountain_address,
		auto_reconnect,
	)
	.await?;

	KeepRunning().await;

	Ok(())
}

use crate::CLI::Run::Modes::KeepRunning::Fn as KeepRunning;

use std::{path::PathBuf, sync::Arc};

use crate::{
	Binary::{
		Build::{RuntimeBuild, ServiceRegister},
		Main::Entry::{
			Contract::{
				BuildResult::Struct as BuildResult,
				ExtensionInfo::Struct as ExtensionInfo,
				ValidationResult::Struct as ValidationResult,
			},
			Struct as Entry,
		},
	},
	CLI::Verb::Enum,
	Host::Configuration::Config::Struct as HostConfig,
	Transport::{
		Channel::{
			GRPCTransport,
			IPCTransport::Struct as IPCTransport,
			WASMTransport::Struct as WASMTransportImpl,
		},
		Strategy::Transport::Enum as TransportEnum,
	},
	WASM::Engine::Runtime::{
		Contract::WASMConfig::Struct as WASMConfig,
		Struct as WASMRuntime,
	},
};
