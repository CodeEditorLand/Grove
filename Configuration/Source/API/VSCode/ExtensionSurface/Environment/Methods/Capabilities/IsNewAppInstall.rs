//! # VSCode::ExtensionSurface::Environment::Methods::Capabilities::IsNewAppInstall: Whether this is a fresh install
//!
//! ## Contract
//!
//! - Whether this is a fresh install.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Whether this is a fresh install.
	pub fn IsNewAppInstall(&self) -> bool {
		Hosted::Environment::Read::String("VSCODE_NEW_INSTALL")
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
