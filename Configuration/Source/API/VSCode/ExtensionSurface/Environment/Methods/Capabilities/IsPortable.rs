//! # VSCode::ExtensionSurface::Environment::Methods::Capabilities::IsPortable: Whether the application is portable
//!
//! ## Contract
//!
//! - Whether the application is portable.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Whether the application is portable.
	pub fn IsPortable(&self) -> bool {
		Hosted::Environment::Read::String("VSCODE_PORTABLE")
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
