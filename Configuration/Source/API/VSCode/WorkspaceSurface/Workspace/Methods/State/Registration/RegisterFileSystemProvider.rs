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
