//! # VSCode::ExtensionSurface::Environment::Methods::Identity::AppHost: Get the application host kind (`desktop`, `web` or `cli`)
//!
//! ## Contract
//!
//! - Get the application host kind (`desktop`, `web` or `cli`).
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Get the application host kind (`desktop`, `web` or `cli`).
	pub fn AppHost(&self) -> String {
		std::env::var("VSCODE_APP_HOST")
			.unwrap_or_else(|_| "desktop".to_string())
	}
}
