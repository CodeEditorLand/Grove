//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Documents::PrimeTextDocuments: Prime the cached open text documents
//!
//! ## Contract
//!
//! - Prime the cached open text documents.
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
	/// Prime the cached open text documents.
	pub fn PrimeTextDocuments(&self, documents:Vec<serde_json::Value>) {
		if let Ok(mut Cache) = self.documents.write() {
			*Cache = documents;
		}
	}
}
