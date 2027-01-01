//! # VSCode::ExtensionSurface::Environment::Methods::Platform::IsLinux: Check if running on Linux (compile-time target)
//!
//! ## Contract
//!
//! - Check if running on Linux (compile-time target).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Check if running on Linux (compile-time target).
	pub fn IsLinux(&self) -> bool { Hosted::Platform::Is_Linux::Const }
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
