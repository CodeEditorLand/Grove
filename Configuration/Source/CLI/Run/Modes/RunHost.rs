//! # CLI::Run::Modes::RunHost: serve the Grove gRPC host adapter
//!
//! ## Contract
//!
//! - Runs Grove as a gRPC host server: builds the outbound transport and the
//!   WASM runtime from the CLI's WASI and cache options, builds the extension
//!   host over them, optionally loads and activates `Extension`, wraps the host
//!   in `Host::Server::HostServer`, and serves `GroveService` +
//!   `GroveEventStream` on `ListenAddress` until Ctrl+C; the host is shut down
//!   after the server stops.
//! - `transport_type` selects the outbound peer transport (`"grpc"`, `"ipc"`,
//!   `"wasm"`); `"wasm"` starts connected without an external peer.
//! - `grpc_address` is the peer endpoint of the outbound gRPC transport, not
//!   the listen address.
//!
//! ## Limits
//!
//! - The outbound transport is connected before the server binds: a
//!   `grpc`/`ipc` peer must be reachable when the process starts.
//! - An extension that fails to load or activate aborts startup with the host
//!   error; no partial server is started.
//!
//! ## Hierarchy
//!
//! - `Fn`: the only item.

/// Serve Grove as a gRPC host until Ctrl+C.
pub(in crate::CLI::Run) async fn Fn(
	Extension: Option<PathBuf>,

	ListenAddress: String,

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
	crate::dev_log!("grove", "Starting Grove gRPC host server...");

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

	if let Some(path) = Extension {
		crate::dev_log!("extensions", "Loading extension from: {:?}", path);

		let ext_id = host.LoadExtension(&path).await?;

		let activation = host.activate(&ext_id).await?;

		if !activation.success {
			anyhow::bail!(
				"failed to activate extension {}: {}",
				ext_id,
				activation.error.unwrap_or_else(|| {
					"activation reported failure".to_string()
				})
			);
		}

		crate::dev_log!("extensions", "Extension activated: {}", ext_id);
	}

	crate::Host::Server::Methods::Serve::Fn(
		Arc::new(crate::Host::Server::HostServer::new(Arc::new(host))),
		ListenAddress,
	)
	.await
}

use std::{path::PathBuf, sync::Arc};

use crate::{
	Binary::Build::RuntimeBuild,
	CLI::Run::Setup::Parse_PreopenedDir::Fn as Parse_PreopenedDir,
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
