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
	source:PathBuf,

	output:PathBuf,

	opt_level:String,

	Target:Option<String>,
) -> anyhow::Result<()> {

	crate::dev_log!("wasm", "Building WASM module from: {:?}", source);

	crate::dev_log!("wasm", "Output path: {:?}", output);

	crate::dev_log!("wasm", "Optimization level: {}", opt_level);

	if {
		let Eliminated:BuildResult =
			Entry::BuildWASMModule(source, output, opt_level, Target).await?;

		Eliminated
	}
	.success()

	{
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
