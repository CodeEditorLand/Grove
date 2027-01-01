//! # Host::Configuration::Config: how a host is configured
//!
//! ## Contract
//!
//! - `Struct::default() -> Self`: enables lazy activation, sets
//!   `max_extensions` to `MaxConcurrentActivations`, disables hot reload and
//!   API logging, and seeds `~/.vscode/extensions` and `~/.grove/extensions`.
//! - `Struct::ActivationConcurrency(&self) -> usize`: clamps `max_extensions`
//!   to `1..=MaxConcurrentActivations`.
//! - `WithMaxExtensions`, `WithLazyActivation`, `WithHotReload` and
//!   `AddDiscoveryPath` return the modified config.
//! - `MUST` keep `ActivationConcurrency` within `1..=MaxConcurrentActivations`
//!   so the permit pool is never unusable and never over-advertised.
//!
//! ## Limits
//!
//! - There is no execution-timeout field; the effective bound is the WASM
//!   runtime's own `max_execution_time_ms`.

pub mod ActivationConcurrency;

pub mod AddDiscoveryPath;

pub mod Default;

pub mod New;

pub mod WithHotReload;

pub mod WithLazyActivation;

pub mod WithMaxExtensions;

/// Host configuration
#[derive(Debug, Clone)]
pub struct ConfigurationConfiguration {
	/// Maximum number of concurrent extensions
	pub max_extensions: usize,

	/// Enable lazy activation
	pub lazy_activation: bool,

	/// Enable hot reloading
	pub hot_reload: bool,

	/// Extension discovery paths
	pub discovery_paths: Vec<String>,

	/// Enable API logging
	pub api_logging: bool,
	// No execution-timeout field: the effective bound is
	// `WASMConfig::max_execution_time_ms`, which `RuntimeBuild::BuildHost`
	// threads into `ExtensionHostImpl` as the live WASM runtime.
}
