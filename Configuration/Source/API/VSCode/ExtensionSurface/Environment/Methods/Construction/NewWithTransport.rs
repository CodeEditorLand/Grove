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
			session_id:format!("grove-{}", uuid::Uuid::new_v4()),

			transport:Some(transport),
		}
	}
}

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
