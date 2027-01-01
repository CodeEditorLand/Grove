//! # Transport::TransportConfig::New: build the default configuration
//!
//! ## Contract
//!
//! - `Struct::New() -> Self`: returns `Struct::default()`.
//!
//! ## Limits
//!
//! - Delegates to `Default`.

impl TransportConfiguration {

	/// Creates a new `TransportConfig` with default values.
	pub fn New() -> Self { Self::default() }
}

use super::TransportConfiguration;
