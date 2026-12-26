//! # VSCode::CommandSurface::CommandNamespace::Methods::Construction::NewWithTransport: Create a CommandNamespace wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a CommandNamespace wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Create a CommandNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			commands:Arc::new(RwLock::new(HashMap::new())),

			transport:Some(transport),
		}
	}
}

use std::{
	collections::HashMap,
	fmt,
	sync::{Arc, RwLock},
};

use serde_json;

use crate::{
	API::VSCode::CommandSurface::CommandNamespace::Struct,
	Transport::Strategy::Transport::Enum as Transport,
};
