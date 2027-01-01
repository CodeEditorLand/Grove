//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Edits::Save: Ask Mountain to save one document (or all when `uri` is `None`)
//!
//! ## Contract
//!
//! - Ask Mountain to save one document (or all when `uri` is `None`).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// Ask Mountain to save one document (or all when `uri` is `None`).
	pub async fn Save(&self, uri:Option<String>) -> Result<(), String> {
		if self.transport.is_some() {
			let _ = self.Notify(
				"workspace:save",

				serde_json::json!({ "uri": uri.clone() }),
			);
		}

		self.MarkDocumentsSaved(uri.as_deref(), true);

		Ok(())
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
