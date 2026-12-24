//! # VSCode::ExtensionSurface::Environment::Methods::Capabilities::IsNewAppInstall: Whether this is a fresh install
//!
//! ## Contract
//!
//! - Whether this is a fresh install.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Whether this is a fresh install.
	pub fn IsNewAppInstall(&self) -> bool {
		std::env::var("VSCODE_NEW_INSTALL")
			.map(|Value| Value == "1" || Value.eq_ignore_ascii_case("true"))
			.unwrap_or(false)
	}
}

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
