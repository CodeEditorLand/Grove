//! # Binary::Build::RuntimeBuild::BuildMinimalHost: build a minimal host
//!
//! ## Contract
//!
//! - `Struct::BuildMinimalHost(<Transport>) -> Result<ExtensionHostImpl>`:
//!   builds a host with at most 10 extensions, lazy activation and a 64 MB / 10
//!   s non-WASI runtime.
//!
//! ## Limits
//!
//! - Intended for testing; it does not validate the host configuration.

impl Struct {

	/// Build a minimal extension host for testing
	pub async fn BuildMinimalHost(
		transport:Transport,
	) -> Result<ExtensionHostImpl> {
		dev_log!("grove", "Building minimal extension host");

		let host_config = HostConfig::default()
			.WithMaxExtensions(10)
			.WithLazyActivation(true);

		Self::BuildHost(
			transport,

			Arc::new(
				WASMRuntime::new(WASMConfig::new(64, 10000, false)).await?,
			),

			host_config,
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
