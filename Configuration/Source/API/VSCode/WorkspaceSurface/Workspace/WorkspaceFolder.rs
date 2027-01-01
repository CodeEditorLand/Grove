//! # VSCode::WorkspaceSurface::Workspace::WorkspaceFolder: workspace folder entry
//!
//! ## Contract
//!
//! - `WorkspaceWorkspaceFolder`: URI, name and ordinal index of one workspace
//!   folder.
//!
//! ## Limits
//!
//! - Data record only; no filesystem access.

/// A workspace folder entry with URI, name and ordinal index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceWorkspaceFolder {
	/// The uri of the workspace folder
	pub uri: String,

	/// The name of the workspace folder
	pub name: String,

	/// The ordinal number of the workspace folder
	pub index: u32,
}

use serde::{Deserialize, Serialize};
