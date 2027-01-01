//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Folder::OnDidChangeWorkspaceFolders: Subscribe to workspace-folder changes
//!
//! ## Contract
//!
//! - Subscribe to workspace-folder changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// Subscribe to workspace-folder changes.
	pub fn OnDidChangeWorkspaceFolders(&self) -> Disposable {
		self.Subscribe("onDidChangeWorkspaceFolders")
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
			Workspace::WorkspaceSurfaceWorkspace,
			WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration as WorkspaceConfiguration,
			WorkspaceFS::WorkspaceSurfaceWorkspaceFS as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
