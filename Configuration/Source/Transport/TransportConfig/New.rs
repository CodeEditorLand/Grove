//! # Transport::TransportConfig::New: build the default configuration
//!
//! ## Contract
//!
//! - `Struct::New() -> Self`: returns `Struct::default()`.
//!
//! ## Limits
//!
//! - Delegates to `Default`.

use super::Struct;

impl Struct {
	/// Creates a new `TransportConfig` with default values.
	pub fn New() -> Self { Self::default() }
}
