//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Registration::RegisterWorkspaceTimelineProvider: Register a workspace timeline provider for `id`
//!
//! ## Contract
//!
//! - Register a workspace timeline provider for `id`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// Register a workspace timeline provider for `id`.
	pub fn RegisterWorkspaceTimelineProvider(&self, id:&str) -> Disposable {
		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"workspaceTimelineProvider",

			id,

			"",

			"workspace.registerWorkspaceTimelineProvider",

			"workspace.unregisterWorkspaceTimelineProvider",

			"Workspace",

			"registered workspace timeline provider",

			"unregistered workspace timeline provider",
		)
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
