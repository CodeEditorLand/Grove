//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Notebook::OnWillSaveNotebookDocument: Subscribe to will-save notebook events
//!
//! ## Contract
//!
//! - Subscribe to will-save notebook events.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to will-save notebook events.
	pub fn OnWillSaveNotebookDocument(&self) -> Disposable {
		self.Subscribe("onWillSaveNotebookDocument")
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
