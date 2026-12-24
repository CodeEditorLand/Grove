//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Environment::WorkspaceFile: The workspace file path from `VSCODE_WORKSPACE_FILE`
//!
//! ## Contract
//!
//! - The workspace file path from `VSCODE_WORKSPACE_FILE`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// The workspace file path from `VSCODE_WORKSPACE_FILE`.
	pub fn WorkspaceFile(&self) -> Option<String> {
		std::env::var("VSCODE_WORKSPACE_FILE").ok()
	}
}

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
