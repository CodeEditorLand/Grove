//! # Types::Geometry::WorkspaceEdit::Default: an empty workspace edit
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
