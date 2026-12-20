//! # Binary::Build::RuntimeBuild: runtime construction
//!
//! ## Contract
//!
//! - `BuildHost(<Transport>, <Runtime>, <HostConfig>) ->
//!   Result<ExtensionHostImpl>`: builds an extension host over the supplied
//!   live WASM runtime and adds the context `"Failed to build extension host"`.
//! - `BuildHostWithDefaults(<Transport>, <Wasi>, <MemoryMb>, <ExecutionMs>) ->
//!   Result<ExtensionHostImpl>`: builds a `WASMConfig`, creates a `WASMRuntime`
//!   and delegates to `BuildHost` with a default `HostConfig`.
//! - `BuildMinimalHost(<Transport>) -> Result<ExtensionHostImpl>`: builds a
//!   host with at most 10 extensions, lazy activation and a 64 MB / 10 s
//!   non-WASI runtime.
//! - `ValidateConfig(<HostConfig>) -> Result<()>`: returns an error when
//!   `max_extensions` is `0`.
//! - Refuses a failed host construction or runtime creation when the call
//!   returns `Err` (mechanism: `Result` with `anyhow` context).
//!
//! ## Limits
//!
//! - `ValidateConfig` checks only `max_extensions`; execution time is enforced
//!   by the WASM runtime, not the host.
//! - Does not clean up a partially created runtime if host construction fails.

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

	/// Build a Grove extension host with the specified configuration.
	pub async fn BuildHost(
		transport:Transport,

		wasm_runtime:Arc<WASMRuntime>,

		host_config:HostConfig,
	) -> Result<ExtensionHostImpl> {
		dev_log!("grove", "Building Grove extension host");

		// The supplied runtime is the live one: it carries the limits the CLI
		// asked for (memory_limit_mb, max_execution_time_ms, enable_wasi).
		let host = ExtensionHostImpl::WithRuntime(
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
	pub async fn BuildHostWithDefaults(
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

		Self::BuildHost(transport, wasm_runtime, host_config).await
	}

	/// Build a minimal extension host for testing
	pub async fn BuildMinimalHost(
		transport:Transport,
	) -> Result<ExtensionHostImpl> {
		dev_log!("grove", "Building minimal extension host");

		let host_config = HostConfig::default()
			.WithMaxExtensions(10)
			.WithLazyActivation(true);

		let wasm_config = WASMConfig::new(64, 10000, false);

		let wasm_runtime = Arc::new(WASMRuntime::new(wasm_config).await?);

		Self::BuildHost(transport, wasm_runtime, host_config).await
	}

	/// Validate build configuration; fails when `max_extensions` is `0`.
	pub fn ValidateConfig(config:&HostConfig) -> Result<()> {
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

		assert!(RuntimeBuild::ValidateConfig(&valid_config).is_ok());

		let mut invalid_config = HostConfig::default();

		invalid_config.max_extensions = 0;

		assert!(RuntimeBuild::ValidateConfig(&invalid_config).is_err());
	}
}
