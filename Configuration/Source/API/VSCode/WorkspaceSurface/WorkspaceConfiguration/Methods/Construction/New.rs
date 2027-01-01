//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Construction::New: Create a new workspace configuration
//!
//! ## Contract
//!
//! - Create a new workspace configuration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceConfiguration {
	/// Create a new workspace configuration
	///
	/// # Arguments
	///
	/// * `section` - Optional section name to retrieve
	pub fn new(section: Option<String>) -> Self {
		Self {
			cache: Arc::new(RwLock::new(BBTreeMap::new())),

			section,

			transport: None,
		}
	}
}

use std::sync::{Arc, RwLock};

use bbtree::unsync::BBTreeMap;
use serde_json;

use crate::{
	API::VSCode::WorkspaceSurface::WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
