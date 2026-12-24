//! # API::VSCode::CommandSurface::L10nNamespace::Methods::State::Uri: Return the bundle URI from `VSCODE_L10N_URI`, if set
//!
//! ## Contract
//!
//! - Return the bundle URI from `VSCODE_L10N_URI`, if set.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Return the bundle URI from `VSCODE_L10N_URI`, if set.
	pub fn Uri(&self) -> Option<String> {
		std::env::var("VSCODE_L10N_URI").ok()
	}
}

use crate::API::VSCode::CommandSurface::L10nNamespace::Struct;

use std::sync::{Arc, RwLock};

use crate::Transport::Strategy::Transport::Enum as Transport;
