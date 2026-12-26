//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Registration::RegisterTimelineProvider: Register a timeline provider for `id`
//!
//! ## Contract
//!
//! - Register a timeline provider for `id`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register a timeline provider for `id`.
	pub fn RegisterTimelineProvider(&self, id:&str) -> Disposable {
		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"timelineProvider",

			id,

			"",

			"workspace.registerTimelineProvider",

			"workspace.unregisterTimelineProvider",

			"Workspace",

			"registered timeline provider",

			"unregistered timeline provider",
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
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
			Registration,
		},
		WorkspaceSurface::{
			Workspace::Struct,
			WorkspaceConfiguration::Struct as WorkspaceConfiguration,
			WorkspaceFS::Struct as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
