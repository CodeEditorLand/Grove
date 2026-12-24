//! # Binary::BinaryConfig::Default: the default configuration
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: returns `Struct::new()`.
//!
//! ## Limits
//!
//! - Delegates to `New::Struct::new`.

use super::Struct;

impl Default for Struct {
	fn default() -> Self { Self::new() }
}
