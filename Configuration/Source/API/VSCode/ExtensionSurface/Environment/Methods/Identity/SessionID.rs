//! # VSCode::ExtensionSurface::Environment::Methods::Identity::SessionID: Get the current session identifier
//!
//! ## Contract
//!
//! - Get the current session identifier.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Get the current session identifier.
	pub fn SessionID(&self) -> String {
		Hosted::Environment::Read::String("VSCODE_SESSION_ID")
			.unwrap_or_else(|| self.session_id.clone())
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
