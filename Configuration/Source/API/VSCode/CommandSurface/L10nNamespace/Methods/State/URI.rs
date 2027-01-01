//! # API::VSCode::CommandSurface::L10nNamespace::Methods::State::URI: Return the bundle URI from `VSCODE_L10N_URI`, if set
//!
//! ## Contract
//!
//! - Return the bundle URI from `VSCODE_L10N_URI`, if set.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceL10nNamespace {

	/// Return the bundle URI from `VSCODE_L10N_URI`, if set.
	pub fn URI(&self) -> Option<String> {
		Hosted::Environment::Read::String("VSCODE_L10N_URI")
	}
}

use std::sync::{Arc, RwLock};

use crate::{
	API::VSCode::CommandSurface::L10nNamespace::CommandSurfaceL10nNamespace,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
