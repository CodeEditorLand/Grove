//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Registration::CreateFileSystemWatcher: Create a file-system watcher for `glob`
//!
//! ## Contract
//!
//! - Create a file-system watcher for `glob`.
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
