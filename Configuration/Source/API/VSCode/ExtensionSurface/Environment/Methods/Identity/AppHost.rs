//! # VSCode::ExtensionSurface::Environment::Methods::Identity::AppHost: Get the application host kind (`desktop`, `web` or `cli`)
//!
//! ## Contract
//!
//! - Get the application host kind (`desktop`, `web` or `cli`).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Get the application host kind (`desktop`, `web` or `cli`).
	pub fn AppHost(&self) -> String {
		Hosted::Environment::Read::String("VSCODE_APP_HOST")
			.unwrap_or_else(|| "desktop".to_string())
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
