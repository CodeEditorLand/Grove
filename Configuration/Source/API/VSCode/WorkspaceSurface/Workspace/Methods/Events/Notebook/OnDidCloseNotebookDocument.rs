//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Notebook::OnDidCloseNotebookDocument: Subscribe to notebook-document closes
//!
//! ## Contract
//!
//! - Subscribe to notebook-document closes.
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
	/// Subscribe to notebook-document closes.
	pub fn OnDidCloseNotebookDocument(&self) -> Disposable {
		self.Subscribe("onDidCloseNotebookDocument")
	}
}
