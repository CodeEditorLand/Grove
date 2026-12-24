//! # VSCode::ExtensionSurface::Environment::Methods::Identity::RemoteName: Get the remote authority name, if any
//!
//! ## Contract
//!
//! - Get the remote authority name, if any.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Get the remote authority name, if any.
	pub fn RemoteName(&self) -> Option<String> {
		std::env::var("VSCODE_REMOTE_NAME").ok()
	}
}
