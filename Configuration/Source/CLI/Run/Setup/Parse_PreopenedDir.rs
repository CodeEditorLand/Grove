//! # CLI::Run::Setup::Parse_PreopenedDir: Parses one `--PreopenedDir`/`--PreopenedDirRw` grant (`HOST` or
//!
//! ## Contract
//!
//! - Parses one `--PreopenedDir`/`--PreopenedDirRw` grant (`HOST` or.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Parses one `--PreopenedDir`/`--PreopenedDirRw` grant (`HOST` or
/// `HOST=GUEST`) into `(host_path, guest_path)`.
pub(in crate::CLI::Run) fn Fn(Spec:&str) -> anyhow::Result<(String, String)> {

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
