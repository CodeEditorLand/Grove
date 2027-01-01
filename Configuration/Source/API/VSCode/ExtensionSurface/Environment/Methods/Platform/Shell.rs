//! # VSCode::ExtensionSurface::Environment::Methods::Platform::Shell: Get the default shell path
//!
//! ## Contract
//!
//! - Get the default shell path.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Get the default shell path.
	pub fn Shell(&self) -> String {
		Hosted::Environment::Read::String(
			if Hosted::Platform::Is_Windows::Const {
				"COMSPEC"
			} else {
				"SHELL"
			},
		)
		.unwrap_or_else(|| "sh".to_string())
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
