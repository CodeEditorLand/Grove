//! # CLI::Run::Setup::Parse_PreopenedDir: parses one `--PreopenedDir`/`--PreopenedDirRw` grant (`HOST` or `HOST=GUEST`) into `(host_path, guest_path)`
//!
//! ## Contract
//!
//! - parses one `--PreopenedDir`/`--PreopenedDirRw` grant (`HOST` or
//!   `HOST=GUEST`) into `(host_path, guest_path)`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Parses one `--PreopenedDir`/`--PreopenedDirRw` grant (`HOST` or
/// `HOST=GUEST`) into `(host_path, guest_path)`.
pub(in crate::CLI::Run) fn Fn(Spec: &str) -> anyhow::Result<(String, String)> {
	let Spec = Spec.trim();

	if Spec.is_empty() {
		anyhow::bail!("empty WASI preopened directory grant");
	}

	match Spec.split_once('=') {
		Some((Host, Guest)) => {
			let Host = Host.trim();

			let Guest = Guest.trim();

			if Host.is_empty() || Guest.is_empty() {
				anyhow::bail!(
					"invalid WASI preopened directory grant '{}': expected \
					 HOST or HOST=GUEST",
					Spec
				);
			}

			Ok((Host.to_string(), Guest.to_string()))
		},

		None => Ok((Spec.to_string(), Spec.to_string())),
	}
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
