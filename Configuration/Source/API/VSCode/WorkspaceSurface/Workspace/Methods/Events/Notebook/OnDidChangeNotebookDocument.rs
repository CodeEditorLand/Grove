//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Notebook::OnDidChangeNotebookDocument: Subscribe to notebook-document changes
//!
//! ## Contract
//!
//! - Subscribe to notebook-document changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to notebook-document changes.
	pub fn OnDidChangeNotebookDocument(&self) -> Disposable {
		self.Subscribe("onDidChangeNotebookDocument")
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
