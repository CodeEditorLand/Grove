//! # CLI::Run::Modes::RunValidation: Validate an extension manifest
//!
//! ## Contract
//!
//! - Validate an extension manifest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Validate an extension manifest.
pub(in crate::CLI::Run) async fn Fn(
	manifest_path: PathBuf,

	detailed: bool,
) -> anyhow::Result<()> {
	crate::dev_log!(
		"extensions",
		"Validating extension manifest: {:?}",
		manifest_path
	);

	let result_row: ValidationResultRow =
		Entry::ValidateExtension(&manifest_path, detailed).await?;

	let result = result_row.Project();

	if result.is_valid {
		crate::dev_log!("extensions", "Extension manifest is valid");

		if detailed {
			Hosted::BestEffort_Stdout!("{:#?}\n", result);
		}
	} else {
		crate::dev_log!(
			"extensions",
			"error: extension manifest validation failed"
		);

		return Err(anyhow::anyhow!("Validation failed"));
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
				ExtensionInfo::ContractExtensionInfoRow as ExtensionInfo,
				ValidationResult::{
					ContractValidationResult as ValidationResult,
					ValidationResultRow,
				},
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
