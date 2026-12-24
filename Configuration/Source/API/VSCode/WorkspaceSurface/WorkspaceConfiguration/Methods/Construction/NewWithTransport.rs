//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Construction::NewWithTransport: Create a workspace configuration wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a workspace configuration wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Create a workspace configuration wired to a Mountain transport.
	///
	/// # Arguments
	///
	/// * `section` - Optional section name to retrieve
	/// * `transport` - Active Mountain transport
	pub fn NewWithTransport(
		section:Option<String>,

		transport:Arc<Transport>,
	) -> Self {
		Self {
			cache:Arc::new(RwLock::new(BBTreeMap::new())),

			section,

			transport:Some(transport),
		}
	}
}

use crate::API::VSCode::WorkspaceSurface::WorkspaceConfiguration::Struct;

use std::sync::{Arc, RwLock};

use bbtree::unsync::BBTreeMap;
use serde_json;

use crate::Transport::Strategy::Transport::Enum as Transport;
