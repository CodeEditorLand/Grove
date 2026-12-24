//! # VSCode::WorkspaceSurface::WorkspaceFs::Methods::Construction::NewWithTransport: Create a filesystem namespace wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a filesystem namespace wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Create a filesystem namespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self { transport:Some(transport) }
	}
}

use crate::API::VSCode::WorkspaceSurface::WorkspaceFs::Struct;

use std::sync::Arc;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
