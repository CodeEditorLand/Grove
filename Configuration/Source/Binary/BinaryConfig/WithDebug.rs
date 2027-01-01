//! # Binary::BinaryConfig::WithDebug: set debug mode
//!
//! ## Contract
//!
//! - `Struct::WithDebug(<Flag>) -> Self`: sets `debug` and returns the config.
//!
//! ## Limits
//!
//! - Does not change the compiled-in debug assertions.

impl BinaryConfiguration {

	/// Set debug mode
	pub fn WithDebug(mut self, debug:bool) -> Self {
		self.debug = debug;

		self
	}
}

use super::BinaryConfiguration;
