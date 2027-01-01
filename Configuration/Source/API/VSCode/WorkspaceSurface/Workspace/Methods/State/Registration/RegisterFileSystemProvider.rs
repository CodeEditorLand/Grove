//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Registration::RegisterFileSystemProvider: Register a file-system provider for `scheme`
//!
//! ## Contract
//!
//! - Register a file-system provider for `scheme`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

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
