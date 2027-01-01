//! # VSCode::ExtensionSurface::Environment::Methods::Identity::AppName: Get the app name from `VSCODE_APP_NAME`; defaults to `"VS Code"`
//!
//! ## Contract
//!
//! - Get the app name from `VSCODE_APP_NAME`; defaults to `"VS Code"`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Get the app name from `VSCODE_APP_NAME`; defaults to `"VS Code"`.
	pub fn AppName(&self) -> String {
		Hosted::Environment::Read::String("VSCODE_APP_NAME")
			.unwrap_or_else(|| "VS Code".to_string())
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
