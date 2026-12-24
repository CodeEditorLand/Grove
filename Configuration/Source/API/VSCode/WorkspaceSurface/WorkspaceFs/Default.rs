//! # VSCode::WorkspaceSurface::WorkspaceFs::Default: default namespace
//!
//! ## Contract
//!
//! - `Default` delegates to `Struct::new` (no transport).
//!
//! ## Limits
//!
//! - Same as `new`.

use super::Struct;

impl Default for Struct {
	fn default() -> Self { Self::new() }
}
