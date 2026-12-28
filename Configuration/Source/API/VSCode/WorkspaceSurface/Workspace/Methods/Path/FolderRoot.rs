//! # VSCode::WorkspaceSurface::Workspace::Methods::Path::FolderRoot: Return the filesystem root of a folder (its URI without the scheme)
//!
//! ## Contract
//!
//! - Return the filesystem root of a folder (its URI without the scheme).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Return the filesystem root of a folder (its URI without the scheme).
	pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn FolderRoot(
		Folder:&WorkspaceFolder,
	) -> String {
		Self::StripURI(&Folder.uri)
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
			Workspace::{Struct, WorkspaceFolder::Struct as WorkspaceFolder},
			WorkspaceConfiguration::Struct as WorkspaceConfiguration,
			WorkspaceFS::Struct as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
