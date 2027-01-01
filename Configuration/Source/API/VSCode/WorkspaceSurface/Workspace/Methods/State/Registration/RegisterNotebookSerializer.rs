//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Registration::RegisterNotebookSerializer: Register a notebook serializer for `id`
//!
//! ## Contract
//!
//! - Register a notebook serializer for `id`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// Register a notebook serializer for `id`.
	pub fn RegisterNotebookSerializer(&self, id:&str) -> Disposable {
		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"notebookSerializer",

			id,

			"",

			"workspace.registerNotebookSerializer",

			"workspace.unregisterNotebookSerializer",

			"Workspace",

			"registered notebook serializer",

			"unregistered notebook serializer",
		)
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
