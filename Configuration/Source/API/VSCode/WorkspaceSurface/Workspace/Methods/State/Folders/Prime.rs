//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Folders::Prime: Store folders in the cache for `WorkspaceFolders`
//!
//! ## Contract
//!
//! - Store folders in the cache for `WorkspaceFolders`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Store folders in the cache for `WorkspaceFolders`.
	pub fn Prime(&self, folders:Vec<WorkspaceFolder>) {
		if let Ok(mut Cache) = self.folders.write() {
			*Cache = folders;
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
			Workspace::{Struct, WorkspaceFolder::Struct as WorkspaceFolder},
			WorkspaceConfiguration::Struct as WorkspaceConfiguration,
			WorkspaceFS::Struct as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
