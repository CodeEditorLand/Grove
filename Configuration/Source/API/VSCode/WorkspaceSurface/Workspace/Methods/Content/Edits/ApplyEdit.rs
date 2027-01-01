//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Edits::ApplyEdit: Apply a workspace edit
//!
//! ## Contract
//!
//! - Apply a workspace edit.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// Apply a workspace edit.
	pub async fn ApplyEdit(
		&self,

		edit:serde_json::Value,
	) -> Result<serde_json::Value, String> {
		match self
			.Request("workspace:applyEdit", serde_json::json!({ "edit": edit }))
			.await
		{
			Ok(Some(Value)) => Ok(Value),

			Ok(None) => {
				Ok(serde_json::json!({
					"applied": false,
					"error": "workspace:applyEdit returned no result",
				}))
			},

			Err(e) => {
				Ok(serde_json::json!({
					"applied": false,
					"error": e,
				}))
			},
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
