//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Environment::WorkspaceFile: The workspace file path from `VSCODE_WORKSPACE_FILE`
//!
//! ## Contract
//!
//! - The workspace file path from `VSCODE_WORKSPACE_FILE`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// The workspace file path from `VSCODE_WORKSPACE_FILE`.
	pub fn WorkspaceFile(&self) -> Option<String> {
		Hosted::Environment::Read::String("VSCODE_WORKSPACE_FILE")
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
