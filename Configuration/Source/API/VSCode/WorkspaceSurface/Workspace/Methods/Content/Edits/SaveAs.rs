//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Edits::SaveAs: Ask Mountain to save the document at `uri` under a new path
//!
//! ## Contract
//!
//! - Ask Mountain to save the document at `uri` under a new path.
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
