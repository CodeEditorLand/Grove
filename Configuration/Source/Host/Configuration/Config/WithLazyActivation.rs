//! # Host::Configuration::Config::WithLazyActivation: toggle lazy activation
//!
//! ## Contract
//!
//! - `Struct::WithLazyActivation(<Enabled>) -> Self`: sets `lazy_activation`
//!   and returns the config.
//!
//! ## Limits
//!
//! - Does not activate or deactivate any extension.

impl ConfigurationConfiguration {
	/// Enable or disable lazy activation
	pub fn WithLazyActivation(mut self, enabled: bool) -> Self {
		self.lazy_activation = enabled;

		self
	}
}

use super::ConfigurationConfiguration;
