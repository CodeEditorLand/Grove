//! # Host::Configuration::Config::Default: the default host configuration
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: enables lazy activation, sets
//!   `max_extensions` to `MaxConcurrentActivations`, disables hot reload and
//!   API logging, and seeds `~/.vscode/extensions` and `~/.grove/extensions`.
//!
//! ## Limits
//!
//! - Does not read the user's settings or discover extensions.

impl Default for ConfigurationConfiguration {
	fn default() -> Self {
		Self {
			api_logging: false,

			discovery_paths: vec![
				"~/.vscode/extensions".to_string(),
				"~/.grove/extensions".to_string(),
			],

			hot_reload: false,

			lazy_activation: true,

			max_extensions: MaxConcurrentActivations,
		}
	}
}

use super::ConfigurationConfiguration;
use crate::Host::Configuration::Concurrency::MaxConcurrentActivations;
