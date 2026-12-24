//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Folders::WorkspaceFolders: Get workspace folders (sync) from the cache
//!
//! ## Contract
//!
//! - Get workspace folders (sync) from the cache.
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
	/// Get workspace folders (sync) from the cache.
	///
	/// Returns the folders last fetched by `WorkspaceFoldersAsync` or set by
	/// `Prime`; empty until then.
	pub fn WorkspaceFolders(&self) -> Vec<WorkspaceFolder> {
		self.folders.read().map(|Cache| Cache.clone()).unwrap_or_default()
	}
}
