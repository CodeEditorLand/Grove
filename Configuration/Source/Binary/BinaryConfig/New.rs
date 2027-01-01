//! # Binary::BinaryConfig::New: build the binary configuration
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: builds the `grove` configuration with
//!   `CARGO_PKG_VERSION` and `debug` set from `cfg!(debug_assertions)`.
//!
//! ## Limits
//!
//! - Reads compile-time values only.

impl BinaryConfiguration {
	/// Create a new binary configuration
	pub fn new() -> Self {
		Self {
			debug: cfg!(debug_assertions),

			name: "grove".to_string(),

			verbose: false,

			version: env!("CARGO_PKG_VERSION").to_string(),
		}
	}
}

use super::BinaryConfiguration;
