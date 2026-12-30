//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Registration::RegisterFileSystemProvider: Register a file-system provider for `scheme`
//!
//! ## Contract
//!
//! - Register a file-system provider for `scheme`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register a file-system provider for `scheme`.
	pub fn RegisterFileSystemProvider(&self, scheme:&str) -> Disposable {
		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"fileSystemProvider",

			scheme,

			"",

			"workspace.registerFileSystemProvider",

			"workspace.unregisterFileSystemProvider",

			"Workspace",

			"registered file system provider",

			"unregistered file system provider",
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
