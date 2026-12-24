//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Folder::OnDidDeleteFiles: Subscribe to file-deletion events
//!
//! ## Contract
//!
//! - Subscribe to file-deletion events.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to file-deletion events.
	pub fn OnDidDeleteFiles(&self) -> Disposable {
		self.Subscribe("onDidDeleteFiles")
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
