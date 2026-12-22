//! # Host::Config: how a host is configured
//!
//! ## Contract
//!
//! - `HostConfig::default() -> Self`: enables lazy activation, sets
//!   `max_extensions` to `MaxConcurrentActivations`, disables hot reload and
//!   API logging, and seeds `~/.vscode/extensions` and `~/.grove/extensions`.
//! - `HostConfig::ActivationConcurrency(&self) -> usize`: clamps
//!   `max_extensions` to `1..=MaxConcurrentActivations`.
//! - `WithMaxExtensions`, `WithLazyActivation`, `WithHotReload` and
//!   `AddDiscoveryPath` return the modified config.
//! - `MUST` keep `ActivationConcurrency` within `1..=MaxConcurrentActivations`
//!   so the permit pool is never unusable and never over-advertised.
//!
//! ## Limits
//!
//! - There is no execution-timeout field; the effective bound is the WASM
//!   runtime's own `max_execution_time_ms`.

use crate::Host::Concurrency::MaxConcurrentActivations;

/// Host configuration
#[derive(Debug, Clone)]
pub struct HostConfig {

	/// Maximum number of concurrent extensions
	pub max_extensions:usize,

	/// Enable lazy activation
	pub lazy_activation:bool,

	/// Enable hot reloading
	pub hot_reload:bool,

	/// Extension discovery paths
	pub discovery_paths:Vec<String>,

	/// Enable API logging
	pub api_logging:bool,

	// No execution-timeout field: the effective bound is
	// `WASMConfig::max_execution_time_ms`, which `RuntimeBuild::BuildHost`
	// threads into `ExtensionHostImpl` as the live WASM runtime.
}

impl Default for HostConfig {

	fn default() -> Self {
		Self {
			api_logging:false,

			discovery_paths:vec![
				"~/.vscode/extensions".to_string(),

				"~/.grove/extensions".to_string(),
			],

			hot_reload:false,

			lazy_activation:true,

			max_extensions:MaxConcurrentActivations,
		}
	}
}

impl HostConfig {

	/// Create a new host configuration
	pub fn new() -> Self { Self::default() }

	/// Set maximum number of extensions
	pub fn WithMaxExtensions(mut self, max:usize) -> Self {
		self.max_extensions = max;

		self
	}

	/// Enable or disable lazy activation
	pub fn WithLazyActivation(mut self, enabled:bool) -> Self {
		self.lazy_activation = enabled;

		self
	}

	/// Enable or disable hot reloading
	pub fn WithHotReload(mut self, enabled:bool) -> Self {
		self.hot_reload = enabled;

		self
	}

	/// Add a discovery path
	pub fn AddDiscoveryPath(mut self, path:String) -> Self {
		self.discovery_paths.push(path);

		self
	}

	/// Number of guest activations this host may run at once
	///
	/// `max_extensions` is the capacity the manager keeps loaded; it is clamped
	/// to [`MaxConcurrentActivations`] because every concurrently activating
	/// guest occupies one blocking thread, and a host configured above that
	/// ceiling would be advertising a pool it does not have. A zero is raised
	/// to one so the permit pool is never unusable.
	pub fn ActivationConcurrency(&self) -> usize {
		self.max_extensions.clamp(1, MaxConcurrentActivations)
	}
}
