//! # VSCode::WorkspaceSurface::WorkspaceFS::Default: default namespace
//!
//! ## Contract
//!
//! - `Default` delegates to `Struct::new` (no transport).
//!
//! ## Limits
//!
//! - Same as `new`.

impl Default for WorkspaceSurfaceWorkspaceFS {

	fn default() -> Self { Self::new() }
}

use super::WorkspaceSurfaceWorkspaceFS;
