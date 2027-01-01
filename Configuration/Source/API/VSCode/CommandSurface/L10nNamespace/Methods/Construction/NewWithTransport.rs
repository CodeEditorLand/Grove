//! # API::VSCode::CommandSurface::L10nNamespace::Methods::Construction::NewWithTransport: Create a new L10nNamespace wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a new L10nNamespace wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceL10nNamespace {
	/// Create a new L10nNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport: Arc<Transport>) -> Self {
		Self { bundle: Arc::new(RwLock::new(None)), transport: Some(transport) }
	}
}

use std::sync::{Arc, RwLock};

use crate::{
	API::VSCode::CommandSurface::L10nNamespace::CommandSurfaceL10nNamespace,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
