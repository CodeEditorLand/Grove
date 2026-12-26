//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Registration::RegisterTextDocumentContentProvider: Register a text-document content provider for `scheme`
//!
//! ## Contract
//!
//! - Register a text-document content provider for `scheme`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register a text-document content provider for `scheme`.
	pub fn RegisterTextDocumentContentProvider(
		&self,

		scheme:&str,
	) -> Disposable {
		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"textDocumentContentProvider",

			scheme,

			"",

			"workspace.registerTextDocumentContentProvider",

			"workspace.unregisterTextDocumentContentProvider",

			"Workspace",

			"registered text document content provider",

			"unregistered text document content provider",
		)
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
