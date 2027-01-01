//! # Binary::BinaryConfig::Default: the default configuration
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: returns `Struct::new()`.
//!
//! ## Limits
//!
//! - Delegates to `New::Struct::new`.

impl Default for BinaryConfiguration {

	fn default() -> Self { Self::new() }
}

use super::BinaryConfiguration;
