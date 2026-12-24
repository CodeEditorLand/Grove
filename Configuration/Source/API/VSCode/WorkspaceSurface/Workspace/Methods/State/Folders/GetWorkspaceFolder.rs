//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Folders::GetWorkspaceFolder: Find the cached workspace folder whose root prefixes `uri`
//!
//! ## Contract
//!
//! - Find the cached workspace folder whose root prefixes `uri`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Find the cached workspace folder whose root prefixes `uri`.
	pub fn GetWorkspaceFolder(&self, uri:&str) -> Option<WorkspaceFolder> {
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
