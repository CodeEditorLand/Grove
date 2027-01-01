//! # Binary::Build::RuntimeBuild::ValidateConfig: validate a host config
//!
//! ## Contract
//!
//! - `Struct::ValidateConfig(<HostConfig>) -> Result<()>`: returns an error
//!   when `max_extensions` is `0`.
//!
//! ## Limits
//!
//! - Checks only `max_extensions`; execution time is enforced by the WASM
//!   runtime, not the host.

impl BuildRuntimeBuild {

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

use anyhow::Result;

use super::BuildRuntimeBuild;

use crate::Host::Configuration::Config::ConfigurationConfiguration as HostConfig;
