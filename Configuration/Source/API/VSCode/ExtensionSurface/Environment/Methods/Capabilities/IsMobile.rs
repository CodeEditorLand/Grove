//! # VSCode::ExtensionSurface::Environment::Methods::Capabilities::IsMobile: Whether this host runs on a mobile device
//!
//! ## Contract
//!
//! - Whether this host runs on a mobile device.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Whether this host runs on a mobile device.
	pub fn IsMobile(&self) -> bool {
		std::env::var("VSCODE_IS_MOBILE")
			.map(|Value| Value == "1" || Value.eq_ignore_ascii_case("true"))
			.unwrap_or(false)
	}
}

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
