//! # VSCode::WorkspaceSurface::Workspace::Methods::Construction::New: Create a new Workspace instance
//!
//! ## Contract
//!
//! - Create a new Workspace instance.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

impl Struct {
	/// Create a new Workspace instance
	pub fn new() -> Self {
		Self {
			documents:Arc::new(RwLock::new(Vec::new())),

			folders:Arc::new(RwLock::new(Vec::new())),

			fs:Arc::new(WorkspaceFs::new()),

			store:Arc::new(ProviderStore::default()),

			transport:None,

			trusted:Arc::new(RwLock::new(true)),
		}
	}
}
