//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Folders::WorkspaceFolders: Get workspace folders (sync) from the cache
//!
//! ## Contract
//!
//! - Get workspace folders (sync) from the cache.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Get workspace folders (sync) from the cache.
	///
	/// Returns the folders last fetched by `WorkspaceFoldersAsync` or set by
	/// `Prime`; empty until then.
	pub fn WorkspaceFolders(&self) -> Vec<WorkspaceFolder> {
		self.folders.read().map(|Cache| Cache.clone()).unwrap_or_default()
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
