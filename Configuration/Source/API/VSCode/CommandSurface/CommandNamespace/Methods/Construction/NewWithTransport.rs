//! # VSCode::CommandSurface::CommandNamespace::Methods::Construction::NewWithTransport: Create a CommandNamespace wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a CommandNamespace wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceCommandNamespace {
	/// Create a CommandNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport: Arc<Transport>) -> Self {
		Self {
			commands: Arc::new(BBTreeMap::new()),

			transport: Some(transport),
		}
	}
}

use std::{fmt, sync::Arc};

use bbtree::BBTreeMap;
use serde_json;

use crate::{
	API::VSCode::CommandSurface::CommandNamespace::CommandSurfaceCommandNamespace,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
