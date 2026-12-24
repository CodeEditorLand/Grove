//! # Host::Configuration::Config::New: build the default host configuration
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: returns `Struct::default()`.
//!
//! ## Limits
//!
//! - Delegates to `Default`.

use super::Struct;

impl Struct {
	/// Create a new host configuration
	pub fn new() -> Self { Self::default() }
}
