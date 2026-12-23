//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> anyhow::Result<()>`: dispatch each parsed verb
//!   to the mode it names; `None` is refused because every mode needs a verb.
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - `MUST` refuse an unrecognised `--Transport` value naming the known
//!   transports (`grpc`, `ipc`, `wasm`) instead of falling back to the default.
//! - Refuses a validation or build result that reports failure (mechanism:
//!   `anyhow::Result`).
//! - `MUST` apply `--Verbose` and `--LogFormat`: `InitLogging` installs a
//!   tracing subscriber with max level `WARN`/`INFO`/`DEBUG`/`TRACE` for
//!   verbose 0/1/2/3+ and JSON output when the format is `json`.
//! - `Standalone` applies the WASI capability flags (`--PreopenedDir`,
//!   `--PreopenedDirRw`, `--WasiEnv`, `--AllowNetwork`) and the engine cache
//!   flags (`--CacheDir`, `--EnableCache`) to the host's `WASMConfig`; a
//!   malformed directory or environment grant is refused before the host is
//!   built.
//!
//! ## Limits
//!
//! - Dispatches only; each mode's build, service and validation work lives in
//!   `Binary::Main::Entry` and the transport modules.
//! - Installs the global tracing subscriber once; a second call replaces
//!   nothing.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.
//!
//! Implementation detail: `InitLogging`, `RunStandalone`, `RunService`,
//! `RunValidation`, `RunBuild`, `RunList` and `KeepRunning` are private helpers
//! used by `Fn` alone.

use std::{path::PathBuf, sync::Arc};

use crate::{
	Binary::{
		Build::{RuntimeBuild, ServiceRegister},
		Main::Entry::{BuildResult, Entry, ExtensionInfo, ValidationResult},
	},
	CLI::Verb::Enum,
	Host::Config::HostConfig,
	Transport::{
		GRPCTransport,
		IPCTransport::IPCTransport,
		Strategy::Transport as TransportEnum,
		WASMTransport::WASMTransportImpl,
	},
	WASM::Runtime::{WASMConfig, WASMRuntime},
};

/// Parses one `--PreopenedDir`/`--PreopenedDirRw` grant (`HOST` or
/// `HOST=GUEST`) into `(host_path, guest_path)`.
fn Parse_PreopenedDir(Spec:&str) -> anyhow::Result<(String, String)> {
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

/// Install the tracing subscriber: `verbose` 0/1/2/3+ selects max level
/// `WARN`/`INFO`/`DEBUG`/`TRACE`; `format == "json"` emits JSON lines.
///
/// ## Parameters
///
/// * `verbose` - Verbosity level (0-3).
/// * `format` - Log format (`"plain"` or `"json"`).
fn InitLogging(verbose:u8, format:&str) -> anyhow::Result<()> {
	use tracing_subscriber::filter::LevelFilter;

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

	Ok(())
}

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
async fn RunStandalone(
	Extension:Option<PathBuf>,

	transport_type:String,

	grpc_address:String,

	wasi:bool,

	memory_limit_mb:u64,

	max_execution_time_ms:u64,

	PreopenedDir:Vec<String>,

	PreopenedDirRw:Vec<String>,

	WasiEnv:Vec<String>,

	AllowNetwork:bool,

	CacheDir:Option<PathBuf>,

	EnableCache:bool,
) -> anyhow::Result<()> {
	crate::dev_log!("grove", "Starting Grove in standalone mode...");

	let transport = match transport_type.as_str() {
		"grpc" => {
			TransportEnum::gRPC(GRPCTransport::Struct::New(&grpc_address)?)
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
	let mut WasmConfig =
		WASMConfig::new(memory_limit_mb, max_execution_time_ms, wasi);

	for Spec in &PreopenedDir {
		let (Host, Guest) = Parse_PreopenedDir(Spec)?;

		WasmConfig.GrantWasiDir(Host, Guest, false);
	}

	for Spec in &PreopenedDirRw {
		let (Host, Guest) = Parse_PreopenedDir(Spec)?;

		WasmConfig.GrantWasiDir(Host, Guest, true);
	}

	for Spec in &WasiEnv {
		let (Key, Value) = Spec.split_once('=').ok_or_else(|| {
			anyhow::anyhow!(
				"invalid --WasiEnv '{}': expected KEY=VALUE",
				Spec
			)
		})?;

		if Key.trim().is_empty() {
			anyhow::bail!("invalid --WasiEnv '{}': empty key", Spec);
		}

		WasmConfig.GrantWasiEnv(Key.trim(), Value);
	}

	if AllowNetwork {
		WasmConfig.AllowWasiNetwork();
	}

	WasmConfig.enable_cache = EnableCache || CacheDir.is_some();

	WasmConfig.cache_dir = CacheDir;

	let host = RuntimeBuild::RuntimeBuild::BuildHost(
		transport,
		Arc::new(WASMRuntime::new(WasmConfig).await?),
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

/// Run Grove as a service connected to Mountain.
async fn RunService(
	mountain_address:String,

	service_name:Option<String>,

	auto_reconnect:bool,
) -> anyhow::Result<()> {
	crate::dev_log!("grove", "Starting Grove as service...");

	let name = service_name.unwrap_or_else(|| "grove-host".to_string());

	crate::dev_log!("grove", "Service name: {}", name);

	crate::dev_log!("grove", "Mountain address: {}", mountain_address);

	// Register with Mountain
	ServiceRegister::ServiceRegister::RegisterWithMountain(
		&name,
		&mountain_address,
		auto_reconnect,
	)
	.await?;

	KeepRunning().await;

	Ok(())
}

/// Validate an extension manifest.
async fn RunValidation(
	manifest_path:PathBuf,

	detailed:bool,
) -> anyhow::Result<()> {
	crate::dev_log!(
		"extensions",
		"Validating extension manifest: {:?}",
		manifest_path
	);

	let result:ValidationResult =
		Entry::ValidateExtension(&manifest_path, detailed).await?;

	if result.is_valid {
		crate::dev_log!("extensions", "Extension manifest is valid");

		if detailed {
			println!("{:#?}", result);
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

/// Build a WASM module from Rust source.
async fn RunBuild(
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

/// List all loaded extensions.
async fn RunList(detailed:bool) -> anyhow::Result<()> {
	crate::dev_log!("extensions", "Listing extensions...");

	let extensions:Vec<ExtensionInfo> = Entry::ListExtensions(detailed).await?;

	if extensions.is_empty() {
		crate::dev_log!("extensions", "No extensions loaded");
	} else {
		println!("Loaded extensions:");

		for ext in extensions {
			if detailed {
				println!("  {:#?}", ext);
			} else {
				println!("  {} ({})", ext.name, ext.version);
			}
		}
	}

	Ok(())
}

/// Keep the process running until Ctrl+C.
///
/// ## Panics
///
/// Panics if the Ctrl+C signal listener cannot be registered.
async fn KeepRunning() {
	crate::dev_log!("lifecycle", "Grove is running. Press Ctrl+C to stop.");

	tokio::signal::ctrl_c().await.expect("Failed to listen for ctrl+c");

	crate::dev_log!("lifecycle", "Shutting down Grove...");
}

/// Dispatch one parsed verb to the mode it names.
///
/// # Errors
///
/// Returns the mode's error, or a refusal when no verb was given.
pub async fn Fn(Verb:Option<Enum>) -> anyhow::Result<()> {
	match Verb {
		Some(Enum::Standalone {
			Common,
			Extension,
			Transport,
			gRPCAddress,
			Wasi,
			MemoryLimitMb,
			MaxExecutionTimeMs,
			PreopenedDir,
			PreopenedDirRw,
			WasiEnv,
			AllowNetwork,
			CacheDir,
			EnableCache,
		}) => {
			InitLogging(Common.Verbose, &Common.LogFormat)?;

			RunStandalone(
				Extension,
				Transport,
				gRPCAddress,
				Wasi,
				MemoryLimitMb,
				MaxExecutionTimeMs,
				PreopenedDir,
				PreopenedDirRw,
				WasiEnv,
				AllowNetwork,
				CacheDir,
				EnableCache,
			)
			.await
		},

		Some(Enum::Service {
			Common,
			MountainAddress,
			ServiceName,
			AutoReconnect,
		}) => {
			InitLogging(Common.Verbose, &Common.LogFormat)?;

			RunService(MountainAddress, ServiceName, AutoReconnect).await
		},

		Some(Enum::Validate { Common, ManifestPath, Detailed }) => {
			InitLogging(Common.Verbose, &Common.LogFormat)?;

			RunValidation(ManifestPath, Detailed).await
		},

		Some(Enum::Build { Common, Source, Output, OptLevel, Target }) => {
			InitLogging(Common.Verbose, &Common.LogFormat)?;

			RunBuild(Source, Output, OptLevel, Target).await
		},

		Some(Enum::List { Common, Detailed }) => {
			InitLogging(Common.Verbose, &Common.LogFormat)?;

			RunList(Detailed).await
		},

		None => {
			Err(anyhow::anyhow!(
				"Grove needs a verb: Standalone, Service, Validate, Build or \
				 List"
			))
		},
	}
}
