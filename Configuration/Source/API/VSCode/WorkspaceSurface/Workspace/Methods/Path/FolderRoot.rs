//! # VSCode::WorkspaceSurface::Workspace::Methods::Path::FolderRoot: Return the filesystem root of a folder (its URI without the scheme)
//!
//! ## Contract
//!
//! - Return the filesystem root of a folder (its URI without the scheme).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {
	/// Return the filesystem root of a folder (its URI without the scheme).
	pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn FolderRoot(
		Folder: &WorkspaceFolder,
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
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		WorkspaceSurface::{
			Workspace::{
				WorkspaceFolder::WorkspaceWorkspaceFolder as WorkspaceFolder,
				WorkspaceSurfaceWorkspace,
			},
			WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration as WorkspaceConfiguration,
			WorkspaceFS::WorkspaceSurfaceWorkspaceFS as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
