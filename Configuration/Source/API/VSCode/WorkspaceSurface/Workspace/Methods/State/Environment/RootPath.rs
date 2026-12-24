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

use crate::API::VSCode::WorkspaceSurface::Workspace::Struct;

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
