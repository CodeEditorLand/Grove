//! # VSCode::ExtensionSurface::Environment::Methods::Platform::UriScheme: Get the URI scheme used for this host
//!
//! ## Contract
//!
//! - Get the URI scheme used for this host.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get the URI scheme used for this host.
	pub fn UriScheme(&self) -> String {
		std::env::var("VSCODE_URI_SCHEME")
			.unwrap_or_else(|_| "vscode".to_string())
	}
}

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
