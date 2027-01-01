//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Registration::CreateFileSystemWatcher: Create a file-system watcher for `glob`
//!
//! ## Contract
//!
//! - Create a file-system watcher for `glob`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// Create a file-system watcher for `glob`.
	pub fn CreateFileSystemWatcher(&self, glob:&str) -> Disposable {
		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"fileSystemWatcher",

			glob,

			"",

			"workspace.createFileSystemWatcher",

			"workspace.disposeFileSystemWatcher",

			"Workspace",

			"created file system watcher",

			"disposed file system watcher",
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
