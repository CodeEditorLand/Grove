//! # VSCode::ExtensionSurface::Environment::Methods::Platform::IsMac: Check if running on macOS (compile-time target)
//!
//! ## Contract
//!
//! - Check if running on macOS (compile-time target).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Check if running on macOS (compile-time target).
	pub fn IsMac(&self) -> bool { Hosted::Platform::Is_MacOS::Const }
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
