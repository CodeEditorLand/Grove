//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Registration::RegisterTaskProvider: Register a task provider for `type`
//!
//! ## Contract
//!
//! - Register a task provider for `type`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register a task provider for `type`.
	pub fn RegisterTaskProvider(&self, Type:&str) -> Disposable {
		Registration::Register_Type::Fn(
			&self.store,

			&self.transport,

			"task",

			Type,

			"workspace.registerTaskProvider",

			"workspace.unregisterTaskProvider",

			"Workspace",

			"registered task provider",

			"unregistered task provider",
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
