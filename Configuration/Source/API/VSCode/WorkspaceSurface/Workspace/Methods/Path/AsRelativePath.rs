//! # VSCode::WorkspaceSurface::Workspace::Methods::Path::AsRelativePath: return `Path` relative to the first cached workspace folder whose root is a prefix of it; otherwise return `Path` unchanged
//!
//! ## Contract
//!
//! - return `Path` relative to the first cached workspace folder whose root
//!   is a prefix of it; otherwise return `Path` unchanged.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {
	/// Return `Path` relative to the first cached workspace folder whose root
	/// is a prefix of it; otherwise return `Path` unchanged.
	///
	/// A folder root is its `file://` URI without the scheme (percent-encoding
	/// is not decoded). On Windows the URI's leading `/` before the drive
	/// letter (`/C:/...`) is URI syntax, not part of the filesystem path, and
	/// is removed so a native `C:\...` path still strips the folder root.
	pub fn AsRelativePath(&self, Path: &str) -> String {
		for Folder in self.WorkspaceFolders() {
			let Root = Self::FolderRoot(&Folder);

			if let Ok(Rest) =
				std::path::Path::new(Path).strip_prefix(Root.as_str())
			{
				return Rest.display().to_string();
			}
		}

		Path.to_string()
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
