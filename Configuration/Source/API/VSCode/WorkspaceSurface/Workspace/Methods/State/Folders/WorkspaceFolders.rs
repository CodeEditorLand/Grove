//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Folders::WorkspaceFolders: Get workspace folders (sync) from the cache
//!
//! ## Contract
//!
//! - Get workspace folders (sync) from the cache.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {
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
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		WorkspaceSurface::{
			Workspace::{
				WorkspaceFolder::WorkspaceWorkspaceFolder as WorkspaceFolder,
				WorkspaceSurfaceWorkspace,
			},
			WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration as WorkspaceConfiguration,
			WorkspaceFS::WorkspaceSurfaceWorkspaceFS as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
