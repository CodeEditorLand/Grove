//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Documents::TextDocuments: Read the cached open text documents
//!
//! ## Contract
//!
//! - Read the cached open text documents.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Read the cached open text documents.
	pub fn TextDocuments(&self) -> Vec<serde_json::Value> {
		self.documents.read().map(|Cache| Cache.clone()).unwrap_or_default()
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
