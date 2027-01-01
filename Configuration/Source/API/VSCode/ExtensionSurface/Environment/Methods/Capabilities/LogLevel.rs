//! # VSCode::ExtensionSurface::Environment::Methods::Capabilities::LogLevel: Get the current log level
//!
//! ## Contract
//!
//! - Get the current log level.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Get the current log level.
	pub fn LogLevel(&self) -> String {
		Hosted::Environment::Read::String("VSCODE_LOG_LEVEL")
			.unwrap_or_else(|| "info".to_string())
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
