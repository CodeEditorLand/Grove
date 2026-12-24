//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Edits::MarkDocumentsSaved: Mark matching cached documents clean after a save/save-as
//!
//! ## Contract
//!
//! - Mark matching cached documents clean after a save/save-as.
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
	/// Mark matching cached documents clean after a save/save-as.
	pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn MarkDocumentsSaved(&self, uri:Option<&str>, include_untitled:bool) {
		let Ok(mut Documents) = self.documents.write() else {
			return;
		};

		for Document in Documents.iter_mut() {
			let ExistingURI =
				Document.get("uri").and_then(serde_json::Value::as_str);

			let Matches = match uri {
				Some(URI) => ExistingURI == Some(URI),

				None => {
					include_untitled
						|| !ExistingURI
							.map(|URI| URI.starts_with("untitled:"))
							.unwrap_or(false)
				},
			};

			if Matches {
				if let Some(Object) = Document.as_object_mut() {
					let _ = Object.insert(
						"isDirty".to_string(),
						serde_json::json!(false),
					);
				}
			}
		}
	}
}
