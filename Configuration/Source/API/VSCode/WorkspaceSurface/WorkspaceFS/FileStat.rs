//! # VSCode::WorkspaceSurface::WorkspaceFS::FileStat: file metadata
//!
//! ## Contract
//!
//! - `WorkspaceFSFileStat`: VS Code `FileType` bits, creation and modification
//!   timestamps and size in bytes; `type` serializes under the `type` wire
//!   name.
//!
//! ## Limits
//!
//! - Missing fields are filled with zero by `ParseFileStat`; no file type is
//!   synthesized from an unknown scheme.

/// Metadata returned by `workspace.fs.stat`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkspaceFSFileStat {
	/// VS Code `FileType` bits.
	#[serde(rename = "type")]
	pub r#type: u32,

	/// Creation timestamp in milliseconds since the Unix epoch.
	pub ctime: u64,

	/// Modification timestamp in milliseconds since the Unix epoch.
	pub mtime: u64,

	/// Size in bytes.
	pub size: u64,
}

use serde::{Deserialize, Serialize};
