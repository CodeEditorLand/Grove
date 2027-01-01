//! # VSCode::ExtensionSurface::Environment::Methods::Identity::AppRoot: Get the app root from `VSCODE_APP_ROOT`; `None` when unset
//!
//! ## Contract
//!
//! - Get the app root from `VSCODE_APP_ROOT`; `None` when unset.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Get the app root from `VSCODE_APP_ROOT`; `None` when unset.
	pub fn AppRoot(&self) -> Option<String> {
		Hosted::Environment::Read::String("VSCODE_APP_ROOT")
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
