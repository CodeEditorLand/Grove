//! # CLI::Run::Modes::RunList: List all loaded extensions
//!
//! ## Contract
//!
//! - List all loaded extensions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// List all loaded extensions.
pub(in crate::CLI::Run) async fn Fn(detailed: bool) -> anyhow::Result<()> {
	crate::dev_log!("extensions", "Listing extensions...");

	let extension_rows: Vec<BinaryExtensionInfoRow> =
		Entry::ListExtensions(detailed).await?;

	let extensions: Vec<ExtensionInfo> =
		extension_rows.into_iter().map(|Row| Row.Project()).collect();

	if extensions.is_empty() {
		crate::dev_log!("extensions", "No extensions loaded");
	} else {
		Hosted::BestEffort_Stdout!("Loaded extensions:\n");

		for ext in extensions {
			if detailed {
				Hosted::BestEffort_Stdout!("  {:#?}\n", ext);
			} else {
				Hosted::BestEffort_Stdout!(
					"  {} ({})\n",
					ext.name,
					ext.version
				);
			}
		}
	}

	Ok(())
}

use std::{path::PathBuf, sync::Arc};

use crate::{
	Binary::{
		Build::{RuntimeBuild, ServiceRegister},
		Main::Entry::{
			Contract::{
				BuildResult::ContractBuildResult as BuildResult,
				ExtensionInfo::{
					BinaryExtensionInfoRow,
					ContractExtensionInfoRow as ExtensionInfo,
				},
				ValidationResult::ContractValidationResult as ValidationResult,
			},
			MainEntryRow as Entry,
		},
	},
	CLI::Verb::CLIVerbEnum,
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
