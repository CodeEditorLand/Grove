//! # VSCode::WorkspaceSurface::Workspace::Methods::Construction::NewWithTransport: Create a Workspace wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a Workspace wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Create a Workspace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			documents:Arc::new(RwLock::new(Vec::new())),

			folders:Arc::new(RwLock::new(Vec::new())),

			fs:Arc::new(WorkspaceFS::NewWithTransport(Arc::clone(&transport))),

			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),

			trusted:Arc::new(RwLock::new(true)),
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
