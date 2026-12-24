//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Edits::SaveAll: Ask Mountain to save every dirty document
//!
//! ## Contract
//!
//! - Ask Mountain to save every dirty document.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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
