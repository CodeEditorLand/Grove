//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Folder::OnDidChangeWorkspaceFolders: Subscribe to workspace-folder changes
//!
//! ## Contract
//!
//! - Subscribe to workspace-folder changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

impl Struct {
	/// Subscribe to workspace-folder changes.
	pub fn OnDidChangeWorkspaceFolders(&self) -> Disposable {
		self.Subscribe("onDidChangeWorkspaceFolders")
	}
}
