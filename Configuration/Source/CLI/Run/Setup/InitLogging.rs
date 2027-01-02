//! # CLI::Run::Setup::InitLogging: install the tracing subscriber: `verbose` 0/1/2/3+ selects max level `WARN`/`INFO`/`DEBUG`/`TRACE`; `format == "json"` emits JSON lines
//!
//! ## Contract
//!
//! - install the tracing subscriber: `verbose` 0/1/2/3+ selects max level
//!   `WARN`/`INFO`/`DEBUG`/`TRACE`; `format == "json"` emits JSON lines.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Install the tracing subscriber: `verbose` 0/1/2/3+ selects max level
/// `WARN`/`INFO`/`DEBUG`/`TRACE`; `format == "json"` emits JSON lines.
///
/// ## Parameters
///
/// * `verbose` - Verbosity level (0-3).
/// * `format` - Log format (`"plain"` or `"json"`).
pub(in crate::CLI::Run) fn Fn(verbose: u8, format: &str) -> anyhow::Result<()> {
	let Level = match verbose {
		0 => LevelFilter::WARN,

		1 => LevelFilter::INFO,

		2 => LevelFilter::DEBUG,

		_ => LevelFilter::TRACE,
	};

	let Builder = tracing_subscriber::fmt()
		.with_max_level(Level)
		.with_target(true)
		.with_ansi(format != "json");

	if format == "json" {
		Builder
			.json()
			.try_init()
			.map_err(|e| anyhow::anyhow!("logging init: {}", e))?;
	} else {
		Builder
			.try_init()
			.map_err(|e| anyhow::anyhow!("logging init: {}", e))?;
	}

	use tracing_subscriber::filter::LevelFilter;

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
