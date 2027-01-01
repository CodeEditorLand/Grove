//! # API::VSCode::CommandSurface::L10nNamespace::Methods::Construction::New: Create a new L10nNamespace instance (local only)
//!
//! ## Contract
//!
//! - Create a new L10nNamespace instance (local only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceL10nNamespace {
	/// Create a new L10nNamespace instance (local only).
	pub fn new() -> Self {
		Self { bundle: Arc::new(RwLock::new(None)), transport: None }
	}
}

use std::sync::{Arc, RwLock};

use crate::{
	API::VSCode::CommandSurface::L10nNamespace::CommandSurfaceL10nNamespace,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
