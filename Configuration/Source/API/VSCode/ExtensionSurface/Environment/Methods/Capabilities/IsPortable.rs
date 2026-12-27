//! # VSCode::ExtensionSurface::Environment::Methods::Capabilities::IsPortable: Whether the application is portable
//!
//! ## Contract
//!
//! - Whether the application is portable.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Whether the application is portable.
	pub fn IsPortable(&self) -> bool {
		std::env::var("VSCODE_PORTABLE")
			.map(|Value| Hosted::Text::Truthy::Fn(&Value))
			.unwrap_or(false)
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::Struct,
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
