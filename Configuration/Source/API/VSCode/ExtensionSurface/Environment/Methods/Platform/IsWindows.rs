//! # VSCode::ExtensionSurface::Environment::Methods::Platform::IsWindows: Check if running on a specific platform (compile-time target)
//!
//! ## Contract
//!
//! - Check if running on a specific platform (compile-time target).
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Check if running on a specific platform (compile-time target).
	pub fn IsWindows(&self) -> bool { cfg!(windows) }
}
