//! # VSCode::WorkspaceSurface::Workspace::Methods::Path::AsRelativePath: Return `Path` relative to the first cached workspace folder whose root
//!
//! ## Contract
//!
//! - Return `Path` relative to the first cached workspace folder whose root.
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
	/// Return `Path` relative to the first cached workspace folder whose root
	/// is a prefix of it; otherwise return `Path` unchanged.
	///
	/// A folder root is its `file://` URI without the scheme (percent-encoding
	/// is not decoded). On Windows the URI's leading `/` before the drive
	/// letter (`/C:/...`) is URI syntax, not part of the filesystem path, and
	/// is removed so a native `C:\...` path still strips the folder root.
	pub fn AsRelativePath(&self, Path:&str) -> String {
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
