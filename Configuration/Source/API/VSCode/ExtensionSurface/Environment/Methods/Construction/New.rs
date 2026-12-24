//! # VSCode::ExtensionSurface::Environment::Methods::Construction::New: Create a new Environment instance
//!
//! ## Contract
//!
//! - Create a new Environment instance
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Create a new Environment instance
	pub fn new() -> Self {
		Self {
			session_id:format!("grove-{}", uuid::Uuid::new_v4()),

			transport:None,
		}
	}
}
