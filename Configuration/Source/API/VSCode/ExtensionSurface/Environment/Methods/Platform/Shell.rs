//! # VSCode::ExtensionSurface::Environment::Methods::Platform::Shell: Get the default shell path
//!
//! ## Contract
//!
//! - Get the default shell path.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Get the default shell path.
	pub fn Shell(&self) -> String {
		let Name = if cfg!(windows) { "COMSPEC" } else { "SHELL" };

		std::env::var(Name).unwrap_or_else(|_| "sh".to_string())
	}
}
