//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Documents::OpenTextDocument: Open the text document at `Uri`
//!
//! ## Contract
//!
//! - Open the text document at `Uri`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Open the text document at `Uri`.
	pub async fn OpenTextDocument(
		&self,

		uri:String,
	) -> Result<Option<String>, String> {
		let reply = match self
			.Request(
				"workspace:openTextDocument",
				serde_json::json!({ "uri": uri.clone() }),
			)
			.await
		{
			Ok(reply) => reply,

			Err(e) => {
				dev_log!("workspace", "[OpenTextDocument] error: {}", e);

				None
			},
		};

		let Some(Value) = reply else {
			if let Some(Document) =
				self.TextDocuments().into_iter().find(|Document| {
					Document
						.get("uri")
						.and_then(serde_json::Value::as_str)
						.map(|Existing| Existing == uri.as_str())
						.unwrap_or(false)
				}) {
				return Ok(Document
					.get("uri")
					.and_then(serde_json::Value::as_str)
					.map(String::from));
			}

			if let Ok(Some(_)) = self.fs.Stat(&uri).await {
				return Ok(Some(uri));
			}

			return Ok(None);
		};

		Ok(match Value {
			serde_json::Value::String(URI) => Some(URI),

			serde_json::Value::Object(Object) => {
				Object
					.get("uri")
					.or_else(|| Object.get("fsPath"))
					.or_else(|| Object.get("path"))
					.and_then(serde_json::Value::as_str)
					.map(String::from)
			},

			_ => None,
		})
	}
}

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
