//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Documents::PrimeTextDocuments: Prime the cached open text documents
//!
//! ## Contract
//!
//! - Prime the cached open text documents.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// Prime the cached open text documents.
	pub fn PrimeTextDocuments(&self, documents:Vec<serde_json::Value>) {
		if let Ok(mut Cache) = self.documents.write() {
			*Cache = documents;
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
