//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Documents::TextDocumentsAsync: Fetch the open text documents from Mountain and cache them
//!
//! ## Contract
//!
//! - Fetch the open text documents from Mountain and cache them.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Fetch the open text documents from Mountain and cache them.
	pub async fn TextDocumentsAsync(
		&self,
	) -> Result<Vec<serde_json::Value>, String> {
		let reply = match self
			.Request("workspace:textDocuments", serde_json::json!({}))
			.await
		{
			Ok(reply) => reply,

			Err(_) => return Ok(self.TextDocuments()),
		};

		let Documents = match reply {
			Some(serde_json::Value::Array(Items)) => Items,

			Some(serde_json::Value::Null) | None => {
				return Ok(self.TextDocuments());
			},

			Some(Other) => {
				return Err(format!(
					"workspace:textDocuments: unexpected reply shape {}",
					Other
				));
			},
		};

		self.PrimeTextDocuments(Documents.clone());

		Ok(Documents)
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
