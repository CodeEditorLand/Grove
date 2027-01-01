//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Edits::SaveAs: Ask Mountain to save the document at `uri` under a new path
//!
//! ## Contract
//!
//! - Ask Mountain to save the document at `uri` under a new path.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// Ask Mountain to save the document at `uri` under a new path.
	pub async fn SaveAs(&self, uri:String) -> Result<Option<String>, String> {
		let reply = match self
			.Request(
				"workspace:saveAs",

				serde_json::json!({ "uri": uri.clone() }),
			)
			.await
		{
			Ok(reply) => reply,

			Err(e) => {
				dev_log!("workspace", "[SaveAs] error: {}", e);

				None
			},
		};

		match reply {
			Some(serde_json::Value::String(Path)) => Ok(Some(Path)),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("path")
					.or_else(|| Object.get("uri"))
					.and_then(serde_json::Value::as_str)
					.map(String::from))
			},

			_ => {
				self.MarkDocumentsSaved(Some(&uri), true);

				Ok(Some(uri))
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
