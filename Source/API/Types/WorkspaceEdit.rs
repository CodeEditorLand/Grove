//! # Types::WorkspaceEdit: Workspace edit
//!
//! ## What this is
//!
//! Workspace edit
//!
//! ## What it refuses
//!
//! - A second home: this type and its impls live in this file alone, so the
//!   definition cannot drift from a copy elsewhere in the facade.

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
