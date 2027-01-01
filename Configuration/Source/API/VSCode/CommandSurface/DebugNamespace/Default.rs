//! # VSCode::CommandSurface::DebugNamespace::Default: default namespace
//!
//! ## Contract
//!
//! - `Default`: builds a namespace with `Struct::new()`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Default for CommandSurfaceDebugNamespace {

	fn default() -> Self { Self::new() }
}

use super::CommandSurfaceDebugNamespace;
