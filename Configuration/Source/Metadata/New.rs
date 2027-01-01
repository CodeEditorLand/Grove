//! # Library::Metadata::New: build the library metadata
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: embeds `CARGO_PKG_VERSION` and
//!   `VERGEN_BUILD_TIMESTAMP`.
//!
//! ## Limits
//!
//! - Reads compile-time environment values only.

impl GroveMetadata {

	/// Creates a new `Struct` with the current build information.
	pub fn new() -> Self {
		Self {
			build_timestamp:env!("VERGEN_BUILD_TIMESTAMP").to_string(),

			version:Version,
		}
	}
}

use super::GroveMetadata;

use crate::Version::Const as Version;
