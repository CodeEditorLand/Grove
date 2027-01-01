//! # Host::Configuration::Config::WithMaxExtensions: set the extension cap
//!
//! ## Contract
//!
//! - `Struct::WithMaxExtensions(<Max>) -> Self`: sets `max_extensions` and
//!   returns the config.
//!
//! ## Limits
//!
//! - Does not clamp the value; `ActivationConcurrency` clamps on read.

impl ConfigurationConfiguration {

	/// Set maximum number of extensions
	pub fn WithMaxExtensions(mut self, max:usize) -> Self {
		self.max_extensions = max;

		self
	}
}

use super::ConfigurationConfiguration;
