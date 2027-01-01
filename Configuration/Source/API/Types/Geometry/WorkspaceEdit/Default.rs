//! # Types::Geometry::WorkspaceEdit::Default: an empty workspace edit
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: returns `Struct::new()`.
//!
//! ## Limits
//!
//! - Delegates to `New::Struct::new`.

impl Default for GeometryWorkspaceEdit {

	fn default() -> Self { Self::new() }
}

use super::GeometryWorkspaceEdit;
