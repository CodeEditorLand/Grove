//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Registration::RegisterNotebookSerializer: Register a notebook serializer for `id`
//!
//! ## Contract
//!
//! - Register a notebook serializer for `id`.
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
