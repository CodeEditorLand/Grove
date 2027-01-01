//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Folders::GetWorkspaceFolder: Find the cached workspace folder whose root prefixes `uri`
//!
//! ## Contract
//!
//! - Find the cached workspace folder whose root prefixes `uri`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {
	/// Find the cached workspace folder whose root prefixes `uri`.
	pub fn GetWorkspaceFolder(&self, uri: &str) -> Option<WorkspaceFolder> {
		let Candidate = Self::StripURI(uri);

		for Folder in self.WorkspaceFolders() {
			let Root = Self::FolderRoot(&Folder);

			if Candidate == Root
				|| Candidate
					.starts_with(&format!("{}/", Root.trim_end_matches('/')))
				|| Candidate
					.starts_with(&format!("{}\\", Root.trim_end_matches('/')))
			{
				return Some(Folder);
			}
		}

		None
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
