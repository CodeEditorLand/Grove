//! # VSCode::WorkspaceSurface::WorkspaceFS::Methods::Construction::NewWithTransport: Create a filesystem namespace wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a filesystem namespace wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceFS {

	/// Create a filesystem namespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self { transport:Some(transport) }
	}
}

use std::sync::Arc;

use base64::Engine;

use serde::{Deserialize, Serialize};

use serde_json;

use crate::{
	API::VSCode::WorkspaceSurface::WorkspaceFS::WorkspaceSurfaceWorkspaceFS,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
