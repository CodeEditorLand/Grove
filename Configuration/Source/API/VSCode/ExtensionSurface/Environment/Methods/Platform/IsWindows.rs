//! # VSCode::ExtensionSurface::Environment::Methods::Platform::IsWindows: Check if running on a specific platform (compile-time target)
//!
//! ## Contract
//!
//! - Check if running on a specific platform (compile-time target).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Check if running on a specific platform (compile-time target).
	pub fn IsWindows(&self) -> bool { Hosted::Platform::Is_Windows::Const }
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
