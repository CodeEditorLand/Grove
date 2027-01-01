//! # Types::Geometry::WorkspaceEdit::New: an empty workspace edit
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: starts with an empty `changes` map.
//!
//! ## Limits
//!
//! - Holds no file operations.

impl GeometryWorkspaceEdit {
	/// Create a new workspace edit
	pub fn new() -> Self { Self { changes: Some(BBTreeMap::new()) } }
}

use bbtree::unsync::BBTreeMap;

use super::GeometryWorkspaceEdit;
