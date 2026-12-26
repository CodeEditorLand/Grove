//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Environment::PrimeTrusted: Prime the workspace-trust flag
//!
//! ## Contract
//!
//! - Prime the workspace-trust flag.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Prime the workspace-trust flag.
	pub fn PrimeTrusted(&self, trusted:bool) {
		if let Ok(mut Cache) = self.trusted.write() {
			*Cache = trusted;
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
