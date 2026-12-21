//! # Binary::Main::Entry: the Grove binary entry point
//!
//! ## Contract
//!
//! - `run(<Args>) -> Result<()>`: dispatches on `mode` (`standalone`,
//!   `service`, `validate`) and returns an error for any other value.
//! - `RunStandalone`: creates the transport, builds the host with the CLI
//!   limits, optionally loads and activates an extension, waits for Ctrl+C and
//!   shuts the host down.
//! - `RunService`: logs registration with Mountain only when the `gRPC` feature
//!   is enabled, then waits for Ctrl+C.
//! - `RunValidation`: validates the extension path required by `--extension`,
//!   failing when the manifest is missing or invalid.
//! - `ValidateExtension(<Path>, <Detailed>) -> Result<ValidationResult>`:
//!   checks path existence and parses `package.json`; reports errors in the
//!   result.
//! - `BuildWASMModule(<Source>, <Output>, <OptLevel>, <Target>) ->
//!   Result<BuildResult>`: reads the `.wasm` source, compiles it with
//!   `WASMRuntime::CompileModule`, copies the bytes to `<Output>` (creating its
//!   parent directory) and returns the measured compile time; refuses an
//!   unreadable source, a module Wasmtime rejects, or an unwritable output.
//! - `ListExtensions(<Detailed>) -> Result<Vec<ExtensionInfo>>`: discovers
//!   extensions from the host's configured discovery paths, reads each
//!   `package.json` for `name` and `version`, and reports `is_active: false`; a
//!   directory without a readable manifest is skipped.
//! - Refuses an unknown mode or a failed extension activation when the call
//!   returns `Err` (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - `BuildWASMModule` validates and copies a pre-built `.wasm` file; it does
//!   not invoke rustc/cargo for a `wasm32-wasi` source tree, and `<OptLevel>`
//!   and `<Target>` are accepted but unused.
//! - `ListExtensions` reports discovery state only: it creates a fresh manager
//!   (default discovery paths) and marks every entry inactive rather than
//!   querying a running host's activation state.
//! - `RunService` does not honour `auto_reconnect` and skips registration
//!   without the `gRPC` feature.
//! - `WaitForShutdown` panics if the Ctrl+C listener cannot be installed.

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};

use crate::{
	Binary::{Build::RuntimeBuild::RuntimeBuild, Main::CLIArgs::CLIArgs},
	Transport::Strategy::Transport,
	dev_log,
};

/// Grove entry point manager
pub struct Entry;

impl Entry {
	/// Main entry point for the Grove binary
	pub async fn run(args:CLIArgs) -> Result<()> {
		dev_log!("lifecycle", "Starting Grove v{}", env!("CARGO_PKG_VERSION"));

		dev_log!("lifecycle", "Mode: {}", args.mode);

		match args.mode.as_str() {
			"standalone" => Self::RunStandalone(args).await,

			"service" => Self::RunService(args).await,

			"validate" => Self::RunValidation(args).await,

			_ => Err(anyhow::anyhow!("Unknown mode: {}", args.mode)),
		}
	}

	/// Run in standalone mode
	async fn RunStandalone(args:CLIArgs) -> Result<()> {
		dev_log!("grove", "Starting Grove in standalone mode");

		// Create transport
		let transport = Self::CreateTransport(&args).await?;

		// Create extension host from the CLI-supplied limits. The runtime built
		// inside is the one the host runs, so --memory-limit-mb,
		// --max-execution-time and --wasi are live.
		let host = RuntimeBuild::BuildHostWithDefaults(
			transport,
			args.wasi,
			args.memory_limit_mb,
			args.max_execution_time_ms,
		)
		.await
		.context("Failed to create extension host")?;

		// Load and activate extension if specified
		match args.Extension {
			Some(extension_path) => {
				let path = PathBuf::from(extension_path);

				host.LoadExtension(&path).await?;

				let report = host.ActivateAll().await?;

				if !report.IsComplete() {
					for failure in &report.failed {
						dev_log!(
							"extensions",
							"error: extension failed to activate: {}: {:#}",
							failure.extension_id,
							failure.error
						);
					}

					let ids:Vec<&str> = report
						.failed
						.iter()
						.map(|failure| failure.extension_id.as_str())
						.collect();

					return Err(anyhow::anyhow!(
						"{} of {} extension(s) failed to activate: {}",
						report.failed.len(),
						report.Attempted(),
						ids.join(", ")
					));
				}

				dev_log!(
					"extensions",
					"Activated {} extension(s)",
					report.activated.len()
				);
			},

			None => {
				dev_log!(
					"grove",
					"No extension specified, running in daemon mode"
				);
			},
		}

		// Keep running until interrupted
		Self::WaitForShutdown().await;

		// Shutdown host
		host.shutdown().await?;

		Ok(())
	}

	/// Run as a service
	async fn RunService(args:CLIArgs) -> Result<()> {
		dev_log!("grove", "Starting Grove as service");

		// Placeholder transport; registration opens its own connection.
		let _transport = Transport::default();

		// Register with Mountain (the `grpc` feature gates the registration
		// path; the former `gRPC` spelling never matched the declared feature)
		#[cfg(feature = "grpc")]
		{
			match crate::Binary::Build::ServiceRegister::ServiceRegister::RegisterWithMountain(
				"grove-host",

				&args.mountain_address,

				true, // auto reconnect
			)
			.await
			{
				Ok(_) => dev_log!("grove", "Registered with Mountain"),

				Err(e) => {
					dev_log!(
						"grove",

						"warn: failed to register with Mountain: {}",

						e
					)
				},
			}
		}

		#[cfg(not(feature = "grpc"))]
		{
			dev_log!(
				"grpc",
				"gRPC feature not enabled, skipping Mountain registration"
			);
		}

		// Keep running
		Self::WaitForShutdown().await;

		Ok(())
	}

	/// Validate an extension
	async fn RunValidation(args:CLIArgs) -> Result<()> {
		dev_log!("extensions", "Validating extension");

		let extension_path = args.Extension.ok_or_else(|| {
			anyhow::anyhow!("Extension path required for validation")
		})?;

		let path = PathBuf::from(extension_path);

		let result = Self::ValidateExtension(&path, false).await?;

		if result.is_valid {
			dev_log!("extensions", "Extension validation passed");

			Ok(())
		} else {
			dev_log!("extensions", "error: extension validation failed");

			Err(anyhow::anyhow!("Validation failed"))
		}
	}

	/// Validate an extension manifest at `path`.
	pub async fn ValidateExtension(
		path:&PathBuf,

		detailed:bool,
	) -> Result<ValidationResult> {
		dev_log!("extensions", "Validating extension at: {:?}", path);

		// Check if path exists
		if !path.exists() {
			return Ok(ValidationResult {
				errors:vec![format!("Path does not exist: {:?}", path)],
				is_valid:false,
			});
		}

		let mut errors = Vec::new();

		// Parse package.json
		let package_json_path = path.join("package.json");

		if package_json_path.exists() {
			match tokio::fs::read_to_string(&package_json_path).await {
				Ok(content) => {
					match serde_json::from_str::<serde_json::Value>(&content) {
						Ok(_) => {
							dev_log!("extensions", "Valid package.json found");
						},

						Err(e) => {
							errors.push(format!("Invalid package.json: {}", e));
						},
					}
				},

				Err(e) => {
					errors.push(format!("Failed to read package.json: {}", e));
				},
			}
		} else {
			errors.push("package.json not found".to_string());
		}

		let is_valid = errors.is_empty();

		if detailed && !errors.is_empty() {
			for error in &errors {
				dev_log!("extensions", "Validation error: {}", error);
			}
		}

		Ok(ValidationResult { errors, is_valid })
	}

	/// Build a WASM module: read the source bytes, compile them with Wasmtime,
	/// and copy them to the output path.
	pub async fn BuildWASMModule(
		source:PathBuf,

		output:PathBuf,

		_opt_level:String,

		_target:Option<String>,
	) -> Result<BuildResult> {
		dev_log!("wasm", "Building WASM module from: {:?}", source);

		dev_log!("wasm", "Output: {:?}", output);

		let start = std::time::Instant::now();

		let bytes = std::fs::read(&source).with_context(|| {
			format!("Failed to read WASM source: {}", source.display())
		})?;

		let runtime = crate::WASM::Runtime::WASMRuntime::new(
			crate::WASM::Runtime::WASMConfig::default(),
		)
		.await
		.context("Failed to create WASM runtime")?;

		runtime.CompileModule(&bytes).with_context(|| {
			format!("Failed to compile WASM module: {}", source.display())
		})?;

		if let Some(parent) = output.parent() {
			if !parent.as_os_str().is_empty() {
				std::fs::create_dir_all(parent).with_context(|| {
					format!(
						"Failed to create WASM output directory: {}",
						parent.display()
					)
				})?;
			}
		}

		std::fs::write(&output, &bytes).with_context(|| {
			format!("Failed to write WASM output: {}", output.display())
		})?;

		Ok(BuildResult {
			compile_time_ms:start.elapsed().as_millis() as u64,

			output_path:output,

			success:true,
		})
	}

	/// List discovered extensions with name, version and path.
	pub async fn ListExtensions(detailed:bool) -> Result<Vec<ExtensionInfo>> {
		dev_log!("extensions", "Listing extensions");

		let runtime = Arc::new(
			crate::WASM::Runtime::WASMRuntime::new(
				crate::WASM::Runtime::WASMConfig::default(),
			)
			.await
			.context("Failed to create WASM runtime")?,
		);

		let manager = crate::Host::ExtensionManager::ExtensionManagerImpl::new(
			runtime,
			crate::Host::Config::HostConfig::default(),
		);

		let mut Out:Vec<ExtensionInfo> = Vec::new();

		for Path in manager.DiscoverExtensions().await? {
			let Manifest = Path.join("package.json");

			let Ok(Text) = std::fs::read_to_string(&Manifest) else {
				continue;
			};

			let Ok(JSON) = serde_json::from_str::<serde_json::Value>(&Text)
			else {
				continue;
			};

			let Name = JSON
				.get("name")
				.and_then(serde_json::Value::as_str)
				.unwrap_or_default()
				.to_string();

			let Version = JSON
				.get("version")
				.and_then(serde_json::Value::as_str)
				.unwrap_or_default()
				.to_string();

			if detailed {
				dev_log!(
					"extensions",
					"Extension: {}@{} ({})",
					Name,
					Version,
					Path.display()
				);
			}

			Out.push(ExtensionInfo {
				is_active:false,
				name:Name,
				path:Path,
				version:Version,
			});
		}

		Ok(Out)
	}

	/// Create transport based on arguments
	///
	/// Async because the WASM arm builds a `WASMRuntime` on the ambient
	/// reactor.
	async fn CreateTransport(args:&CLIArgs) -> Result<Transport> {
		match args.transport.as_str() {
			"grpc" => {
				use crate::Transport::GRPCTransport;

				Ok(Transport::gRPC(
					GRPCTransport::Struct::New(&args.grpc_address)
						.context("Failed to create gRPC transport")?,
				))
			},

			"ipc" => {
				use crate::Transport::IPCTransport::IPCTransport;

				Ok(Transport::IPC(
					IPCTransport::New()
						.context("Failed to create IPC transport")?,
				))
			},

			"wasm" => {
				use crate::Transport::WASMTransport::WASMTransportImpl;

				Ok(Transport::WASM(
					WASMTransportImpl::new(
						args.wasi,
						args.memory_limit_mb,
						args.max_execution_time_ms,
					)
					.await
					.context("Failed to create WASM transport")?,
				))
			},

			_ => Ok(Transport::default()),
		}
	}

	/// Wait for shutdown signal
	async fn WaitForShutdown() {
		dev_log!("lifecycle", "Grove is running. Press Ctrl+C to stop.");

		tokio::signal::ctrl_c().await.expect("Failed to listen for ctrl+c");

		dev_log!("lifecycle", "Shutdown signal received");
	}
}

impl Default for Entry {
	fn default() -> Self { Self }
}

/// Validation result
#[derive(Debug, Clone)]
pub struct ValidationResult {
	/// Whether validation passed
	pub is_valid:bool,

	/// Validation errors
	pub errors:Vec<String>,
}

/// Build result
#[derive(Debug, Clone)]
pub struct BuildResult {
	/// Whether build succeeded
	pub success:bool,

	/// Output path
	pub output_path:PathBuf,

	/// Compile time in ms
	pub compile_time_ms:u64,
}

impl BuildResult {
	/// Check if build succeeded
	pub fn success(&self) -> bool { self.success }
}

/// Extension info for listing
#[derive(Debug, Clone)]
pub struct ExtensionInfo {
	/// Extension name
	pub name:String,

	/// Extension version
	pub version:String,

	/// Extension path
	pub path:PathBuf,

	/// Is active
	pub is_active:bool,
}

#[cfg(test)]
mod Test {
	use super::*;

	#[tokio::test]
	async fn test_entry_default() {
		let entry = Entry::default();

		// Just test that it can be created
		let _ = entry;
	}

	#[tokio::test]
	async fn test_validate_extension_nonexistent() {
		let result = Entry::ValidateExtension(
			&PathBuf::from("/nonexistent/path"),
			false,
		)
		.await
		.unwrap();

		assert!(!result.is_valid);

		assert!(!result.errors.is_empty());
	}

	#[test]
	fn test_cli_args_default() {
		let args = CLIArgs::default();

		assert_eq!(args.mode, "standalone");

		assert!(args.wasi);
	}

	#[test]
	fn test_build_result() {
		let result = BuildResult {
			compile_time_ms:1000,

			output_path:PathBuf::from("/test/output.wasm"),

			success:true,
		};

		assert!(result.success());

		assert_eq!(result.compile_time_ms, 1000);
	}
}
