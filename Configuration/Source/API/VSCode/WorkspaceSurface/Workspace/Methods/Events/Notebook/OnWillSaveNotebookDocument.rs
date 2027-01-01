//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Notebook::OnWillSaveNotebookDocument: Subscribe to will-save notebook events
//!
//! ## Contract
//!
//! - Subscribe to will-save notebook events.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// Subscribe to will-save notebook events.
	pub fn OnWillSaveNotebookDocument(&self) -> Disposable {
		self.Subscribe("onWillSaveNotebookDocument")
	}
}

use std::sync::{Arc, RwLock};

use base64::Engine;

use serde::{Deserialize, Serialize};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		WorkspaceSurface::{
			Workspace::WorkspaceSurfaceWorkspace,
			WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration as WorkspaceConfiguration,
			WorkspaceFS::WorkspaceSurfaceWorkspaceFS as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
