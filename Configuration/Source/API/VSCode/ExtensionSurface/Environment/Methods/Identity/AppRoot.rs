//! # VSCode::ExtensionSurface::Environment::Methods::Identity::AppRoot: Get the app root from `VSCODE_APP_ROOT`; `None` when unset
//!
//! ## Contract
//!
//! - Get the app root from `VSCODE_APP_ROOT`; `None` when unset.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get the app root from `VSCODE_APP_ROOT`; `None` when unset.
	pub fn AppRoot(&self) -> Option<String> {
		std::env::var("VSCODE_APP_ROOT").ok()
	}
}

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
