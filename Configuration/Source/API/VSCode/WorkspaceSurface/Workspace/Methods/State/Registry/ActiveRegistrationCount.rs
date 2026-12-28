//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Registry::ActiveRegistrationCount: Number of active workspace-level registrations
//!
//! ## Contract
//!
//! - Number of active workspace-level registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Number of active workspace-level registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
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
