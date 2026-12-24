//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Construction::New: Create a new workspace configuration
//!
//! ## Contract
//!
//! - Create a new workspace configuration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WorkspaceSurface::WorkspaceConfiguration::Struct;

use std::sync::{Arc, RwLock};

use bbtree::unsync::BBTreeMap;
use serde_json;

use crate::Transport::Strategy::Transport::Enum as Transport;

impl Struct {
	/// Create a new workspace configuration
	///
	/// # Arguments
	///
	/// * `section` - Optional section name to retrieve
	pub fn new(section:Option<String>) -> Self {
		Self {
			cache:Arc::new(RwLock::new(BBTreeMap::new())),

			section,

			transport:None,
		}
	}
}
