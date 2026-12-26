//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Environment::RootPath: The first workspace folder root path
//!
//! ## Contract
//!
//! - The first workspace folder root path.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// The first workspace folder root path.
	pub fn RootPath(&self) -> Option<String> {
		self.WorkspaceFolders()
			.into_iter()
			.next()
			.map(|Folder| Self::FolderRoot(&Folder))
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
