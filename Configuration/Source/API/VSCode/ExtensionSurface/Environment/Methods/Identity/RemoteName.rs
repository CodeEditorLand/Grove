//! # VSCode::ExtensionSurface::Environment::Methods::Identity::RemoteName: Get the remote authority name, if any
//!
//! ## Contract
//!
//! - Get the remote authority name, if any.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Get the remote authority name, if any.
	pub fn RemoteName(&self) -> Option<String> {
		Hosted::Environment::Read::String("VSCODE_REMOTE_NAME")
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
