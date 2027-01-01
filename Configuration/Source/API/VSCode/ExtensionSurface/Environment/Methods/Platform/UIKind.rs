//! # VSCode::ExtensionSurface::Environment::Methods::Platform::UIKind: Get the UI kind (`desktop` or `web`)
//!
//! ## Contract
//!
//! - Get the UI kind (`desktop` or `web`).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Get the UI kind (`desktop` or `web`).
	pub fn UIKind(&self) -> String {
		Hosted::Environment::Read::String("VSCODE_UI_KIND")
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
