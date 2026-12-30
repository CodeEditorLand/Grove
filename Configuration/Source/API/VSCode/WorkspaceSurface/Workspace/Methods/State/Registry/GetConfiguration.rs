//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Registry::GetConfiguration: Get workspace configuration
//!
//! ## Contract
//!
//! - Get workspace configuration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Get workspace configuration
	pub fn GetConfiguration(
		&self,

		section:Option<String>,
	) -> WorkspaceConfiguration {
		match &self.transport {
			Some(t) => {
				WorkspaceConfiguration::NewWithTransport(section, Arc::clone(t))
			},

			None => WorkspaceConfiguration::new(section),
		}
	}
}

use std::sync::{Arc, RwLock};

use base64::Engine;

use serde::{Deserialize, Serialize};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
			Registration,
		},
		WorkspaceSurface::{
			Workspace::Struct,
			WorkspaceConfiguration::Struct as WorkspaceConfiguration,
			WorkspaceFS::Struct as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
