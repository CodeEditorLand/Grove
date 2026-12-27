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
pub(in crate::CLI::Run) async fn Fn(detailed:bool) -> anyhow::Result<()> {
	crate::dev_log!("extensions", "Listing extensions...");

	let extensions:Vec<ExtensionInfo> = Entry::ListExtensions(detailed).await?;

	if extensions.is_empty() {
		crate::dev_log!("extensions", "No extensions loaded");
	} else {
		Print(format_args!("Loaded extensions:\n"));

		for ext in extensions {
			if detailed {
				Print(format_args!("  {:#?}\n", ext));
			} else {
				Print(format_args!("  {} ({})\n", ext.name, ext.version));
			}
		}
	}

	Ok(())
}

/// Best-effort stdout write: a closed pipe must not abort the CLI.
fn Print(Arguments:std::fmt::Arguments<'_>) {
	let _ = std::io::Write::write_fmt(&mut std::io::stdout(), Arguments);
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
