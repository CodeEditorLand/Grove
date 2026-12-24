//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Folders::Prime: Store folders in the cache for `WorkspaceFolders`
//!
//! ## Contract
//!
//! - Store folders in the cache for `WorkspaceFolders`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WorkspaceSurface::Workspace::Struct;

use crate::API::VSCode::WorkspaceSurface::Workspace::WorkspaceFolder::Struct as WorkspaceFolder;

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

impl Struct {
	/// Store folders in the cache for `WorkspaceFolders`.
	pub fn Prime(&self, folders:Vec<WorkspaceFolder>) {
		if let Ok(mut Cache) = self.folders.write() {
			*Cache = folders;
		}
	}
}
