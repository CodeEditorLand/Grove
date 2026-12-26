//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Folder::OnWillDeleteFiles: Subscribe to will-delete events
//!
//! ## Contract
//!
//! - Subscribe to will-delete events.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to will-delete events.
	pub fn OnWillDeleteFiles(&self) -> Disposable {
		self.Subscribe("onWillDeleteFiles")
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
