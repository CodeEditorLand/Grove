//! # VSCode::WorkspaceSurface::Workspace::Methods::Construction::New: Create a new Workspace instance
//!
//! ## Contract
//!
//! - Create a new Workspace instance.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {
	/// Create a new Workspace instance
	pub fn new() -> Self {
		Self {
			documents: Arc::new(RwLock::new(Vec::new())),

			folders: Arc::new(RwLock::new(Vec::new())),

			fs: Arc::new(WorkspaceFS::new()),

			store: Arc::new(ProviderStore::default()),

			transport: None,

			trusted: Arc::new(RwLock::new(true)),
		}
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
