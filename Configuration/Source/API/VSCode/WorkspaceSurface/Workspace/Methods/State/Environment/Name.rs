//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Environment::Name: The workspace name, derived from the first folder or the environment
//!
//! ## Contract
//!
//! - The workspace name, derived from the first folder or the environment.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// The workspace name, derived from the first folder or the environment.
	pub fn Name(&self) -> Option<String> {
		if let Some(Folder) = self.WorkspaceFolders().into_iter().next() {
			return Some(Folder.name);
		}

		std::env::var("VSCODE_WORKSPACE_NAME").ok()
	}
}

use crate::API::VSCode::WorkspaceSurface::Workspace::Struct;

use std::sync::{Arc, RwLock};

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::{
	Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore, Registration},
	WorkspaceSurface::{
		WorkspaceConfiguration::Struct as WorkspaceConfiguration,
		WorkspaceFs::Struct as WorkspaceFs,
	},
};
