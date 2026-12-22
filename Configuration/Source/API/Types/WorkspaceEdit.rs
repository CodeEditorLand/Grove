//! # Types::WorkspaceEdit: workspace edit
//!
//! ## Contract
//!
//! - `WorkspaceEdit`: optional `changes` mapping each resource URI to its
//!   `TextEdit` list.
//! - `WorkspaceEdit::new() -> Self`: starts with an empty `changes` map;
//!   `Default` uses it.
//!
//! ## Limits
//!
//! - Supports only whole-document `changes`; it has no rename, create or delete
//!   file operations.

use serde::{Deserialize, Serialize};

use crate::API::Types::TextEdit::TextEdit;

/// Workspace edit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceEdit {

	/// Holds changes to existing resources
	pub changes:Option<std::collections::HashMap<String, Vec<TextEdit>>>,
}

impl WorkspaceEdit {

	/// Create a new workspace edit
	pub fn new() -> Self {
		Self { changes:Some(std::collections::HashMap::new()) }
	}
}

impl Default for WorkspaceEdit {

	fn default() -> Self { Self::new() }
}
