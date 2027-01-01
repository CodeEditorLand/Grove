//! # VSCode::WindowSurface::Window::Default: default namespace
//!
//! ## Contract
//!
//! - `Default`: builds a namespace with `Struct::new()`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Default for WindowSurfaceWindow {

	fn default() -> Self { Self::new() }
}

use super::WindowSurfaceWindow;
