//! # VSCode::WorkspaceSurface::WorkspaceFS::Methods::Construction::New: Create a new filesystem namespace with no transport
//!
//! ## Contract
//!
//! - Create a new filesystem namespace with no transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceFS {

	/// Create a new filesystem namespace with no transport.
	pub fn new() -> Self { Self { transport:None } }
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
