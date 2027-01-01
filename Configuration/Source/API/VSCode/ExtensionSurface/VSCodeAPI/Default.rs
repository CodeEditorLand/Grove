//! # VSCode::ExtensionSurface::VSCodeAPI::Default: the local facade
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: returns `Struct::new()`.
//!
//! ## Limits
//!
//! - Delegates to `New::Struct::new`.

impl Default for ExtensionSurfaceVSCodeAPI {

	fn default() -> Self { Self::new() }
}

use super::ExtensionSurfaceVSCodeAPI;
