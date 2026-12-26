//! # Host::Configuration::Config::WithHotReload: toggle hot reloading
//!
//! ## Contract
//!
//! - `Struct::WithHotReload(<Enabled>) -> Self`: sets `hot_reload` and returns
//!   the config.
//!
//! ## Limits
//!
//! - Does not watch any file.

impl Struct {

	/// Enable or disable hot reloading
	pub fn WithHotReload(mut self, enabled:bool) -> Self {
		self.hot_reload = enabled;

		self
	}
}

use super::Struct;
