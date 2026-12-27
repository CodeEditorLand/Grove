//! # VSCode::ExtensionSurface::Environment::Methods::Platform::Shell: Get the default shell path
//!
//! ## Contract
//!
//! - Get the default shell path.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get the default shell path.
	pub fn Shell(&self) -> String {
		std::env::var(if Hosted::Platform::Is_Windows::Const {
			"COMSPEC"
		} else {
			"SHELL"
		})
			.unwrap_or_else(|_| "sh".to_string())
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::Struct,
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
