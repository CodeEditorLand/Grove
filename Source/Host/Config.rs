//! # Host::Config: how a host is configured
//!
//! ## What this is
//!
//! The settings a host is built from - extension capacity, lazy activation, hot
//! reloading, discovery paths and API logging - with a `Default` that mirrors
//! the extension directories a VS Code user would already have.
//!
//! ## What it refuses
//!
//! - A concurrency the host cannot honour: `ActivationConcurrency` clamps
//!   `max_extensions` to `Concurrency::MAX_CONCURRENT_ACTIVATIONS` and raises a
//!   zero to one, so the permit pool is never unusable and never
//!   over-advertised.
//! - A bound that nothing enforces: the execution timeout is deliberately not a
//!   field here, because the effective bound is the WASM runtime's own
//!   `max_execution_time_ms` rather than a configuration value nothing reads.

use crate::Host::Concurrency::MAX_CONCURRENT_ACTIVATIONS;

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
	// `activation_timeout_ms` was removed here: it was set
	// from the CLI but read by nothing in Grove, so it advertised a bound that
	// never existed. The effective execution bound is
	// `WASMConfig::max_execution_time_ms`, which `RuntimeBuild::build_host`
	// now threads into `ExtensionHostImpl` as the live WASM runtime.
}

impl Default for HostConfig {
	fn default() -> Self {
		Self {
			max_extensions:MAX_CONCURRENT_ACTIVATIONS,

			lazy_activation:true,

			hot_reload:false,

			discovery_paths:vec![
				"~/.vscode/extensions".to_string(),
				"~/.grove/extensions".to_string(),
			],

			api_logging:false,
		}
	}
}

impl HostConfig {
	/// Create a new host configuration
	pub fn new() -> Self { Self::default() }

	/// Set maximum number of extensions
	pub fn with_max_extensions(mut self, max:usize) -> Self {
		self.max_extensions = max;

		self
	}

	/// Enable or disable lazy activation
	pub fn with_lazy_activation(mut self, enabled:bool) -> Self {
		self.lazy_activation = enabled;

		self
	}

	/// Enable or disable hot reloading
	pub fn with_hot_reload(mut self, enabled:bool) -> Self {
		self.hot_reload = enabled;

		self
	}

	/// Add a discovery path
	pub fn add_discovery_path(mut self, path:String) -> Self {
		self.discovery_paths.push(path);

		self
	}

	/// Number of guest activations this host may run at once
	///
	/// `max_extensions` is the capacity the manager keeps loaded; it is clamped
	/// to [`MAX_CONCURRENT_ACTIVATIONS`] because every concurrently activating
	/// guest occupies one blocking thread, and a host configured above that
	/// ceiling would be advertising a pool it does not have. A zero is raised
	/// to one so the permit pool is never unusable.
	pub fn activation_concurrency(&self) -> usize {
		self.max_extensions.clamp(1, MAX_CONCURRENT_ACTIVATIONS)
	}
}
