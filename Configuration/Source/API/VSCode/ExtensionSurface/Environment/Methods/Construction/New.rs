//! # VSCode::ExtensionSurface::Environment::Methods::Construction::New: Create a new Environment instance
//!
//! ## Contract
//!
//! - Create a new Environment instance
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Create a new Environment instance
	pub fn new() -> Self {
		Self {
			session_id:format!("grove-{}", Hosted::Identity::UUID::Mint()),

			transport:None,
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
