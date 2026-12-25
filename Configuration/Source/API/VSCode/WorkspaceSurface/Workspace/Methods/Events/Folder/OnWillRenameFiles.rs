//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Folder::OnWillRenameFiles: Subscribe to will-rename events
//!
//! ## Contract
//!
//! - Subscribe to will-rename events.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to will-rename events.
	pub fn OnWillRenameFiles(&self) -> Disposable {
		self.Subscribe("onWillRenameFiles")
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
			WorkspaceFs::Struct as WorkspaceFs,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
