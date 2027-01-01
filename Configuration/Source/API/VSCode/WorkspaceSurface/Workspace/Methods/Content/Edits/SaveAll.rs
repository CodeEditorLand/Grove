//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Edits::SaveAll: Ask Mountain to save every dirty document
//!
//! ## Contract
//!
//! - Ask Mountain to save every dirty document.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// Ask Mountain to save every dirty document.
	pub async fn SaveAll(&self, include_untitled:bool) -> Result<(), String> {
		if self.transport.is_some() {
			let _ = self.Notify(
				"workspace:saveAll",

				serde_json::json!({ "includeUntitled": include_untitled }),
			);
		}

		self.MarkDocumentsSaved(None, include_untitled);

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
