//! # API::VSCode::CommandSurface::L10nNamespace::Methods::Construction::NewWithTransport: Create a new L10nNamespace wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a new L10nNamespace wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::CommandSurface::L10nNamespace::Struct;

use std::sync::{Arc, RwLock};

use crate::Transport::Strategy::Transport::Enum as Transport;

impl Struct {
	/// Create a new L10nNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self { bundle:Arc::new(RwLock::new(None)), transport:Some(transport) }
	}
}
