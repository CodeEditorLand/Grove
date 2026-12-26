//! # CLI::Run::Setup::InitLogging: Install the tracing subscriber: `verbose` 0/1/2/3+ selects max level
//!
//! ## Contract
//!
//! - Install the tracing subscriber: `verbose` 0/1/2/3+ selects max level.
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
pub(in crate::CLI::Run) fn Fn(verbose:u8, format:&str) -> anyhow::Result<()> {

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
