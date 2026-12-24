//! # Library::Metadata::Version: read the library version
//!
//! ## Contract
//!
//! - `Struct::version(&self) -> &'static str`: returns the version string.
//!
//! ## Limits
//!
//! - Returns the compile-time version; it does not query Cargo at runtime.

use super::Struct;

impl Struct {
	/// Returns the Grove library version string.
	pub fn version(&self) -> &'static str { self.version }
}
