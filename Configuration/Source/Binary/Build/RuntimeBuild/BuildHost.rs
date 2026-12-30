//! # Binary::Build::RuntimeBuild::BuildHost: build a host over a runtime
//!
//! ## Contract
//!
//! - `Struct::BuildHost(<Transport>, <Runtime>, <HostConfig>) ->
//!   Result<ExtensionHostImpl>`: builds an extension host over the supplied
//!   live WASM runtime and adds the context `"Failed to build extension host"`.
//!
//! ## Limits
//!
//! - The supplied runtime is the live one; it carries the limits the CLI asked
//!   for.

impl Struct {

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
}

use std::sync::Arc;

use anyhow::{Context, Result};

use super::Struct;

use crate::{
	Host::{
		Configuration::Config::Struct as HostConfig,
		Extension::ExtensionHost::Struct as ExtensionHostImpl,
	},
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Engine::Runtime::Struct as WASMRuntime,
	dev_log,
};
