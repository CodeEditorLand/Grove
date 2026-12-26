//! # Binary::Build::RuntimeBuild::BuildHostWithDefaults: build a default host
//!
//! ## Contract
//!
//! - `Struct::BuildHostWithDefaults(<Transport>, <Wasi>, <MemoryMb>,
//!   <ExecutionMs>) -> Result<ExtensionHostImpl>`: builds a `WASMConfig`,
//!   creates a `WASMRuntime` and delegates to `BuildHost` with a default
//!   `HostConfig`.
//!
//! ## Limits
//!
//! - Refuses a failed runtime creation as `Err`.

impl Struct {

	/// Build a Grove extension host with default WASM configuration
	pub async fn BuildHostWithDefaults(
		transport:Transport,

		wasi:bool,

		memory_limit_mb:u64,

		max_execution_time_ms:u64,
	) -> Result<ExtensionHostImpl> {
		dev_log!("grove", "Building Grove extension host with defaults");

		Self::BuildHost(
			transport,

			Arc::new(
				WASMRuntime::new(WASMConfig::new(
					memory_limit_mb,

					max_execution_time_ms,

					wasi,
				))
				.await?,
			),

			HostConfig::default(),
		)
		.await
	}
}

use std::sync::Arc;

use anyhow::Result;

use super::Struct;

use crate::{
	Host::{
		Configuration::Config::Struct as HostConfig,
		Extension::ExtensionHost::Struct as ExtensionHostImpl,
	},
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Engine::Runtime::{
		Contract::WASMConfig::Struct as WASMConfig,
		Struct as WASMRuntime,
	},
	dev_log,
};
