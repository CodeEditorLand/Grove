//! # VSCode::WorkspaceSurface::Workspace::Methods::Path::StripURI: Strip a `file://` URI scheme and trailing slash
//!
//! ## Contract
//!
//! - Strip a `file://` URI scheme and trailing slash.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// Strip a `file://` URI scheme and trailing slash.
	pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn StripURI(
		uri:&str,
	) -> String {
		let mut Path = uri.strip_prefix("file://").unwrap_or(uri).to_string();

		#[cfg(windows)]
		{
			Path = Hosted::Path::Strip_Drive_Root::Fn(&Path).to_string();
		}

		Path.trim_end_matches('/').to_string()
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
