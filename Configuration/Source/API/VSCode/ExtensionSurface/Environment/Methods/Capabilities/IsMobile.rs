//! # VSCode::ExtensionSurface::Environment::Methods::Capabilities::IsMobile: Whether this host runs on a mobile device
//!
//! ## Contract
//!
//! - Whether this host runs on a mobile device.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Whether this host runs on a mobile device.
	pub fn IsMobile(&self) -> bool {
		Hosted::Environment::Read::String("VSCODE_IS_MOBILE")
			.map(|Value| Hosted::Text::Truthy::Fn(&Value))
			.unwrap_or(false)
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
