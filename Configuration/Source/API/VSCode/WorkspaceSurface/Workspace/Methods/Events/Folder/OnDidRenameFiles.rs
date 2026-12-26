//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Folder::OnDidRenameFiles: Subscribe to file-rename events
//!
//! ## Contract
//!
//! - Subscribe to file-rename events.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to file-rename events.
	pub fn OnDidRenameFiles(&self) -> Disposable {
		self.Subscribe("onDidRenameFiles")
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
