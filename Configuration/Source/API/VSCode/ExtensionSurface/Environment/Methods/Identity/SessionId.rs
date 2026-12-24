//! # VSCode::ExtensionSurface::Environment::Methods::Identity::SessionId: Get the current session identifier
//!
//! ## Contract
//!
//! - Get the current session identifier.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get the current session identifier.
	pub fn SessionId(&self) -> String {
		std::env::var("VSCODE_SESSION_ID")
			.unwrap_or_else(|_| self.session_id.clone())
	}
}

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
