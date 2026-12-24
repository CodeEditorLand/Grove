//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Notebook::OnDidSaveNotebookDocument: Subscribe to notebook-document saves
//!
//! ## Contract
//!
//! - Subscribe to notebook-document saves.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to notebook-document saves.
	pub fn OnDidSaveNotebookDocument(&self) -> Disposable {
		self.Subscribe("onDidSaveNotebookDocument")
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
