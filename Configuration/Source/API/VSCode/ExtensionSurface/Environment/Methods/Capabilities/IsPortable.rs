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
			.map(|Value| Value == "1" || Value.eq_ignore_ascii_case("true"))
			.unwrap_or(false)
	}
}

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
