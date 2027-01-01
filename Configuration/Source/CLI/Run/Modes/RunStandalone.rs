//! # CLI::Run::Modes::RunStandalone: Runs Grove in standalone mode
//!
//! ## Contract
//!
//! - Runs Grove in standalone mode.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Runs Grove in standalone mode.
///
/// ## Parameters
///
/// * `Extension` - Path to extension directory or manifest.
/// * `transport_type` - Transport type (`"grpc"`, `"ipc"`, `"wasm"`).
/// * `grpc_address` - Listen address for the gRPC server.
/// * `wasi` - Enables WASM WASI support.
/// * `memory_limit_mb` - Memory limit in MB for WASM modules.
/// * `max_execution_time_ms` - Maximum execution time in milliseconds.
pub(in crate::CLI::Run) async fn Fn(
	Extension: Option<PathBuf>,

	transport_type: String,

	grpc_address: String,

	wasi: bool,

	memory_limit_mb: u64,

	max_execution_time_ms: u64,

	PreopenedDir: Vec<String>,

	PreopenedDirRw: Vec<String>,

	WasiEnv: Vec<String>,

	AllowNetwork: bool,

	CacheDir: Option<PathBuf>,

	EnableCache: bool,
) -> anyhow::Result<()> {
	crate::dev_log!("grove", "Starting Grove in standalone mode...");

	let transport = match transport_type.as_str() {
		"grpc" => {
			TransportEnum::gRPC(gRPCTransport::ChannelgRPCTransport::New(
				&grpc_address,
			)?)
		},

		"ipc" => TransportEnum::IPC(IPCTransport::New()?),

		"wasm" => {
			TransportEnum::WASM(
				WASMTransportImpl::new(
					wasi,
					memory_limit_mb,
					max_execution_time_ms,
				)
				.await?,
			)
		},

		Other => {
			anyhow::bail!(
				"Unknown transport '{}'; known transports: grpc, ipc, wasm",
				Other
			)
		},
	};

	crate::dev_log!("transport", "Using transport: {:?}", transport_type);

	// Build the host runtime from the CLI's WASI grants and engine cache
	// options; the transport above is the wire bridge, this is the engine the
	// guest modules compile and run on.
	let mut WASMConfig =
		WASMConfig::new(memory_limit_mb, max_execution_time_ms, wasi);

	for Spec in &PreopenedDir {
		let (Host, Guest) = Parse_PreopenedDir(Spec)?;

		WASMConfig.GrantWasiDir(Host, Guest, false);
	}

	for Spec in &PreopenedDirRw {
		let (Host, Guest) = Parse_PreopenedDir(Spec)?;

		WASMConfig.GrantWasiDir(Host, Guest, true);
	}

	for Spec in &WasiEnv {
		let (Key, Value) = Spec.split_once('=').ok_or_else(|| {
			anyhow::anyhow!("invalid --WasiEnv '{}': expected KEY=VALUE", Spec)
		})?;

		if Key.trim().is_empty() {
			anyhow::bail!("invalid --WasiEnv '{}': empty key", Spec);
		}

		WASMConfig.GrantWasiEnv(Key.trim(), Value);
	}

	if AllowNetwork {
		WASMConfig.AllowWasiNetwork();
	}

	WASMConfig.enable_cache = EnableCache || CacheDir.is_some();

	WASMConfig.cache_dir = CacheDir;

	let host = RuntimeBuild::BuildRuntimeBuild::BuildHost(
		transport,
		Arc::new(WASMRuntime::new(WASMConfig).await?),
		HostConfig::default(),
	)
	.await?;

	match Extension {
		Some(path) => {
			crate::dev_log!("extensions", "Loading extension from: {:?}", path);

			let ext_id = host.LoadExtension(&path).await.map_err(|e| {
				crate::dev_log!(
					"extensions",
					"error: failed to load extension: {}",
					e
				);

				e
			})?;

			crate::dev_log!(
				"extensions",
				"Extension loaded successfully with ID: {}",
				ext_id
			);

			host.activate(&ext_id).await?;

			crate::dev_log!("extensions", "Extension activated");
		},

		None => {
			crate::dev_log!(
				"grove",
				"No extension specified, running in daemon mode"
			);

			KeepRunning().await;
		},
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
	CLI::{
		Run::{
			Modes::KeepRunning::Fn as KeepRunning,
			Setup::Parse_PreopenedDir::Fn as Parse_PreopenedDir,
		},
		Verb::CLIVerbEnum,
	},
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
