//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Edits::MarkDocumentsSaved: Mark matching cached documents clean after a save/save-as
//!
//! ## Contract
//!
//! - Mark matching cached documents clean after a save/save-as.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// Mark matching cached documents clean after a save/save-as.
	pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn MarkDocumentsSaved(
		&self,

		uri:Option<&str>,

		include_untitled:bool,
	) {
		let Ok(mut Documents) = self.documents.write() else {
			return;
		};

		for Document in Documents.iter_mut() {
			let ExistingURI = G!(Document |> Key("uri") |> Texted);

			if match uri {
				Some(URI) => ExistingURI == Some(URI),

				None => {
					include_untitled
						|| !ExistingURI
							.map(|URI| URI.starts_with("untitled:"))
							.unwrap_or(false)
				},
			} {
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
