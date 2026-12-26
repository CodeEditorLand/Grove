//! # API::VSCode::WorkspaceSurface::NotebooksNamespace::Methods::Registration::RegisterNotebookCellStatusBarItemProvider: Register a notebook cell status bar item provider
//!
//! ## Contract
//!
//! - Register a notebook cell status bar item provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register a notebook cell status bar item provider.
	pub fn RegisterNotebookCellStatusBarItemProvider(
		&self,

		ID:&str,
	) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"notebookCellStatusBarItemProvider",

			ID,

			"",

			"notebooks.registerNotebookCellStatusBarItemProvider",

			"notebooks.unregisterNotebookCellStatusBarItemProvider",

			"NotebooksNamespace",

			"registered notebook cell status bar item provider",

			"unregistered notebook cell status bar item provider",
		)
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
		WorkspaceSurface::NotebooksNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
