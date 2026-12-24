//! # VSCode::WorkspaceSurface::Workspace::Methods::Path::FolderRoot: Return the filesystem root of a folder (its URI without the scheme)
//!
//! ## Contract
//!
//! - Return the filesystem root of a folder (its URI without the scheme).
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WorkspaceSurface::Workspace::Struct;

use crate::API::VSCode::WorkspaceSurface::Workspace::WorkspaceFolder::Struct as WorkspaceFolder;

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
	/// Return the filesystem root of a folder (its URI without the scheme).
	pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn FolderRoot(Folder:&WorkspaceFolder) -> String {
		Self::StripURI(&Folder.uri)
	}
}
