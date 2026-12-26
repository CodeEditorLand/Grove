//! # VSCode::ExtensionSurface::Environment::Methods::Platform::IsLinux: Check if running on Linux (compile-time target)
//!
//! ## Contract
//!
//! - Check if running on Linux (compile-time target).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Check if running on Linux (compile-time target).
	pub fn IsLinux(&self) -> bool { cfg!(target_os = "linux") }
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::Struct,
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
