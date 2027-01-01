//! # Library::Metadata::Default: default library metadata
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: returns `Struct::new()`.
//!
//! ## Limits
//!
//! - Delegates to `New::Struct::new`.

impl Default for GroveMetadata {

	fn default() -> Self { Self::new() }
}

use super::GroveMetadata;
