//! # VSCode::ExtensionSurface::Environment::Methods::Platform::URIScheme: Get the URI scheme used for this host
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
	pub fn URIScheme(&self) -> String {
		Hosted::Environment::Read::String("VSCODE_URI_SCHEME")
			.unwrap_or_else(|| "vscode".to_string())
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::Struct,
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
