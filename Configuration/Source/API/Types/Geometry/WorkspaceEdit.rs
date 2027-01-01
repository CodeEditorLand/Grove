//! # Types::Geometry::WorkspaceEdit: workspace edit
//!
//! ## Contract
//!
//! - `GeometryWorkspaceEdit`: optional `changes` mapping each resource URI to its `TextEdit`
//!   list.
//! - `Struct::new() -> Self`: starts with an empty `changes` map; `Default`
//!   uses it.
//!
//! ## Limits
//!
//! - Supports only whole-document `changes`; it has no rename, create or delete
//!   file operations.

pub mod Default;

pub mod New;

/// Workspace edit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeometryWorkspaceEdit {

	/// Holds changes to existing resources
	pub changes:Option<BBTreeMap<String, Vec<TextEdit>>>,
}

use serde::{Deserialize, Serialize};

use crate::API::Types::Geometry::TextEdit::GeometryTextEdit as TextEdit;

use bbtree::unsync::BBTreeMap;
