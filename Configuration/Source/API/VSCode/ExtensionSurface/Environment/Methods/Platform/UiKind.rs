//! # VSCode::ExtensionSurface::Environment::Methods::Platform::UiKind: Get the UI kind (`desktop` or `web`)
//!
//! ## Contract
//!
//! - Get the UI kind (`desktop` or `web`).
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Get the UI kind (`desktop` or `web`).
	pub fn UiKind(&self) -> String {
		std::env::var("VSCODE_UI_KIND")
			.unwrap_or_else(|_| "desktop".to_string())
	}
}
