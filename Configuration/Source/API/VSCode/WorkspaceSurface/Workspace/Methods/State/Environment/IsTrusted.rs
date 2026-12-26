//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Environment::IsTrusted: Whether the workspace is trusted
//!
//! ## Contract
//!
//! - Whether the workspace is trusted.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Whether the workspace is trusted.
	pub fn IsTrusted(&self) -> bool {
		self.trusted.read().map(|Cache| *Cache).unwrap_or(true)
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
