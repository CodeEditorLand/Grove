//! Host Module
//!
//! Provides the core extension hosting functionality for Grove.
//! Manages extension lifecycle, activation, and API bridging.
//!
//! # Architecture
//!
//! ```text
//! +++++++++++++++++++++++++++++++++++++++++++
//! +         Extension Host                 +
//! +++++++++++++++++++++++++++++++++++++++++++
//! +  ExtensionHost  →  Main host controller+
//! +  ExtensionMgr   →  Extension discovery  +
//! +  Activation     →  Event handling       +
//! +  Lifecycle      →  Lifecycle management +
//! +  APIBridge      →  VS Code API proxy    +
//! +++++++++++++++++++++++++++++++++++++++++++
//!           +                    +
//!           ▼                    ▼
//! ++++++++++++++++++++  ++++++++++++++++++++
//! +  WASM Runtime    +  +  Transport       +
//! +  (Executes)      +  +  (Communicates)  +
//! ++++++++++++++++++++  ++++++++++++++++++++
//! ```
//!
//! # Key Components
//!
//! - [`ExtensionHost`] - Main extension host controller
//! - [`ExtensionManager`] - Extension discovery and loading
//! - [`Activation`] - Extension activation event handling
//! - [`Lifecycle`] - Extension lifecycle management
//! - [`APIBridge`] - VS Code API implementation bridge

pub mod Activation;

pub mod APIBridge;

pub mod ExtensionHost;

pub mod ExtensionManager;

pub mod Lifecycle;

/// Upper bound on guest activations that may run at the same time
///
/// A guest's `activate` export is synchronous Wasmtime work: the call runs
/// until the guest returns or its fuel/epoch budget traps it. Each running
/// guest therefore owns one blocking thread, and this constant is the ceiling
/// on how many of those may exist at once.
/// [`HostConfig::activation_concurrency`] clamps the configured capacity to it,
/// and the transport capability reports this same constant, so the advertised
/// concurrency cannot drift from the mechanism that enforces it.
pub const MAX_CONCURRENT_ACTIVATIONS:usize = 100;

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

/// Extension activation result
#[derive(Debug, Clone)]
pub struct ActivationResult {
	/// Extension ID
	pub extension_id:String,

	/// Activation success
	pub success:bool,

	/// Activation time in milliseconds
	pub time_ms:u64,

	/// Error message if failed
	pub error:Option<String>,

	/// Contributed items
	pub contributes:Vec<String>,
}

#[cfg(test)]
mod tests {

	use super::*;

	#[test]
	fn test_host_config_default() {
		let config = HostConfig::default();

		assert_eq!(config.max_extensions, 100);

		assert_eq!(config.lazy_activation, true);
	}

	#[test]
	fn test_host_config_builder() {
		let config = HostConfig::default()
			.with_max_extensions(50)
			.with_lazy_activation(false);

		assert_eq!(config.max_extensions, 50);

		assert_eq!(config.lazy_activation, false);
	}

	#[test]
	fn test_activation_result() {
		let result = ActivationResult {
			extension_id:"test.ext".to_string(),

			success:true,

			time_ms:100,

			error:None,

			contributes:vec!["command.test".to_string()],
		};

		assert_eq!(result.extension_id, "test.ext");

		assert!(result.success);

		assert_eq!(result.contributes.len(), 1);
	}
}
