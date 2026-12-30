//! # VSCode::ExtensionSurface::Environment::Methods::Construction::NewWithTransport: Create an Environment wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create an Environment wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Create an Environment wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			session_id:format!("grove-{}", Hosted::Identity::UUID::Mint()),

			transport:Some(transport),
		}
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::Struct,
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
