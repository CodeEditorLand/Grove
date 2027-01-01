//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Registration::RegisterTextDocumentContentProvider: Register a text-document content provider for `scheme`
//!
//! ## Contract
//!
//! - Register a text-document content provider for `scheme`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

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
