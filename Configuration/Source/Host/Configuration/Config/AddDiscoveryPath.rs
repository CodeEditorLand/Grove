//! # Host::Configuration::Config::AddDiscoveryPath: add a discovery path
//!
//! ## Contract
//!
//! - `Struct::AddDiscoveryPath(<Path>) -> Self`: appends the path to
//!   `discovery_paths` and returns the config.
//!
//! ## Limits
//!
//! - Does not expand or validate the path.

impl ConfigurationConfiguration {

	/// Add a discovery path
	pub fn AddDiscoveryPath(mut self, path:String) -> Self {
		self.discovery_paths.push(path);

		self
	}
}

use super::ConfigurationConfiguration;
