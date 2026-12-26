//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Documents::OpenNotebookDocument: Open the notebook document at `uri`
//!
//! ## Contract
//!
//! - Open the notebook document at `uri`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Open the notebook document at `uri`.
	pub async fn OpenNotebookDocument(
		&self,

		uri:String,
	) -> Result<Option<serde_json::Value>, String> {
		match self
			.Request(
				"workspace:openNotebookDocument",

				serde_json::json!({ "uri": uri.clone() }),
			)
			.await
		{
			Ok(Some(Document)) => Ok(Some(Document)),

			Ok(None) | Err(_) => Ok(Some(serde_json::json!({ "uri": uri }))),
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
