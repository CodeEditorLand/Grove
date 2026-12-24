//! # VSCode::ExtensionSurface::Environment::Methods::Identity::AppName: Get the app name from `VSCODE_APP_NAME`; defaults to `"VS Code"`
//!
//! ## Contract
//!
//! - Get the app name from `VSCODE_APP_NAME`; defaults to `"VS Code"`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get the app name from `VSCODE_APP_NAME`; defaults to `"VS Code"`.
	pub fn AppName(&self) -> String {
		std::env::var("VSCODE_APP_NAME")
			.unwrap_or_else(|_| "VS Code".to_string())
	}
}

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
