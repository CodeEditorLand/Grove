//! # VSCode::CommandSurface::DebugNamespace::Default: default namespace
//!
//! ## Contract
//!
//! - `Default`: builds a namespace with `Struct::new()`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use super::Struct;

impl Default for Struct {
	fn default() -> Self { Self::new() }
}
