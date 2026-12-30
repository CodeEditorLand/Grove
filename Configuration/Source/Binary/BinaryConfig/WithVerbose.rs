//! # Binary::BinaryConfig::WithVerbose: set verbose mode
//!
//! ## Contract
//!
//! - `Struct::WithVerbose(<Flag>) -> Self`: sets `verbose` and returns the
//!   config.
//!
//! ## Limits
//!
//! - Does not enable any logging itself.

impl Struct {

	/// Set verbose mode
	pub fn WithVerbose(mut self, verbose:bool) -> Self {
		self.verbose = verbose;

		self
	}
}

use super::Struct;
