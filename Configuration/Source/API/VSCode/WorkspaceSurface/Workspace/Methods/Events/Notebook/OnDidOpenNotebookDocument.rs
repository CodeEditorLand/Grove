//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Notebook::OnDidOpenNotebookDocument: Subscribe to notebook-document opens
//!
//! ## Contract
//!
//! - Subscribe to notebook-document opens.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to notebook-document opens.
	pub fn OnDidOpenNotebookDocument(&self) -> Disposable {
		self.Subscribe("onDidOpenNotebookDocument")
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
