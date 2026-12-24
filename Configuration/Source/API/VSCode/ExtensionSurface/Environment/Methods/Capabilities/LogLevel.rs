//! # VSCode::ExtensionSurface::Environment::Methods::Capabilities::LogLevel: Get the current log level
//!
//! ## Contract
//!
//! - Get the current log level.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get the current log level.
	pub fn LogLevel(&self) -> String {
		std::env::var("VSCODE_LOG_LEVEL").unwrap_or_else(|_| "info".to_string())
	}
}

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
