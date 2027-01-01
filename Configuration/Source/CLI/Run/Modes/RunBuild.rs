//! # CLI::Run::Modes::RunBuild: Build a WASM module from Rust source
//!
//! ## Contract
//!
//! - Build a WASM module from Rust source.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Build a WASM module from Rust source.
pub(in crate::CLI::Run) async fn Fn(
	source: PathBuf,

	output: PathBuf,

	opt_level: String,

	Target: Option<String>,
) -> anyhow::Result<()> {
	crate::dev_log!("wasm", "Building WASM module from: {:?}", source);

	crate::dev_log!("wasm", "Output path: {:?}", output);

	crate::dev_log!("wasm", "Optimization level: {}", opt_level);

	let Build_Result_Row =
		Entry::BuildWASMModule(source, output, opt_level, Target).await?;

	let Build_Result = Build_Result_Row.Project();

	if Build_Result.success() {
		crate::dev_log!("wasm", "WASM module built successfully");
	} else {
		crate::dev_log!("wasm", "error: WASM module build failed");

		return Err(anyhow::anyhow!("Build failed"));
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
