//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Folder::OnDidGrantWorkspaceTrust: Subscribe to workspace-trust grants
//!
//! ## Contract
//!
//! - Subscribe to workspace-trust grants.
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
	/// Subscribe to workspace-trust grants.
	pub fn OnDidGrantWorkspaceTrust(&self) -> Disposable {
		self.Subscribe("onDidGrantWorkspaceTrust")
	}
}
