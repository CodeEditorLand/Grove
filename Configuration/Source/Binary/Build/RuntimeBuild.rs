//! # Binary::Build::RuntimeBuild: runtime construction
//!
//! ## What this is
//!
//! Builds the Grove extension host from a transport, a live `WASMRuntime`
//! (carrying the CLI's memory/execution/WASI limits) and a `HostConfig`, with
//! `dev_log` lines and context on failure.
//!
//! ## What it refuses
//!
//! - A failed host construction: returns the `anyhow::Error` with the
//!   "Failed to build extension host" context rather than a partial host.

use std::sync::Arc;

use anyhow::{Context, Result};

use crate::{
	Host::{Config::HostConfig, ExtensionHost::ExtensionHostImpl},
	Transport::Strategy::Transport,
	WASM::Runtime::{WASMConfig, WASMRuntime},
	dev_log,
};

/// Runtime build utilities
pub struct RuntimeBuild;

impl RuntimeBuild {
	/// Build a Groove extension host with the specified configuration
	pub async fn build_host(
		transport:Transport,

		wasm_runtime:Arc<WASMRuntime>,

		host_config:HostConfig,
	) -> Result<ExtensionHostImpl> {
		dev_log!("grove", "Building Grove extension host");

		// The supplied runtime is the live one: it carries the limits the CLI
		// asked for (memory_limit_mb, max_execution_time_ms, enable_wasi).
		let host = ExtensionHostImpl::with_runtime(
			transport,
			wasm_runtime,
			host_config,
		)
		.await
		.context("Failed to build extension host")?;

		dev_log!("grove", "Extension host built successfully");

		Ok(host)
	}

	/// Build a Grove extension host with default WASM configuration
	pub async fn build_host_with_defaults(
		transport:Transport,

		wasi:bool,

		memory_limit_mb:u64,

		max_execution_time_ms:u64,
	) -> Result<ExtensionHostImpl> {
		dev_log!("grove", "Building Grove extension host with defaults");

		let wasm_config =
			WASMConfig::new(memory_limit_mb, max_execution_time_ms, wasi);

		let wasm_runtime = Arc::new(WASMRuntime::new(wasm_config).await?);

		let host_config = HostConfig::default();

		Self::build_host(transport, wasm_runtime, host_config).await
	}

	/// Build a minimal extension host for testing
	pub async fn build_minimal_host(
		transport:Transport,
	) -> Result<ExtensionHostImpl> {
		dev_log!("grove", "Building minimal extension host");

		let host_config = HostConfig::default()
			.with_max_extensions(10)
			.with_lazy_activation(true);

		let wasm_config = WASMConfig::new(64, 10000, false);

		let wasm_runtime = Arc::new(WASMRuntime::new(wasm_config).await?);

		Self::build_host(transport, wasm_runtime, host_config).await
	}

	/// Validate build configuration
	pub fn validate_config(config:&HostConfig) -> Result<()> {
		if config.max_extensions == 0 {
			return Err(anyhow::anyhow!("max_extensions must be at least 1"));
		}

		// The execution bound is no longer a HostConfig field: it lives in
		// WASMConfig::max_execution_time_ms and is enforced by the WASM
		// runtime, not by the host.

		Ok(())
	}
}

impl Default for RuntimeBuild {
	fn default() -> Self { Self }
}

#[cfg(test)]
mod Test {

	use super::*;

	#[test]
	fn test_runtime_build_default() {
		let builder = RuntimeBuild::default();

		// Just test that it can be created
		let _ = builder;
	}

	#[test]
	fn test_validate_config() {
		let valid_config = HostConfig::default();

		assert!(RuntimeBuild::validate_config(&valid_config).is_ok());

		let mut invalid_config = HostConfig::default();

		invalid_config.max_extensions = 0;

		assert!(RuntimeBuild::validate_config(&invalid_config).is_err());
	}
}
