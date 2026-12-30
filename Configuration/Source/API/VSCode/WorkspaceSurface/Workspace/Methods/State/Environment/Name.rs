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

		Hosted::Environment::Read::String("VSCODE_WORKSPACE_NAME")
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
