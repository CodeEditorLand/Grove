//! # API::VSCode::WorkspaceSurface::NotebooksNamespace::Methods::Registration::CreateNotebookController: Create a notebook controller
//!
//! ## Contract
//!
//! - Create a notebook controller.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceNotebooksNamespace {
	/// Create a notebook controller.
	pub fn CreateNotebookController(
		&self,

		ID: &str,

		Label: &str,
	) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,
			&self.transport,
			"notebookController",
			ID,
			Label,
			"notebooks.createNotebookController",
			"notebooks.disposeNotebookController",
			"NotebooksNamespace",
			"created notebook controller",
			"disposed notebook controller",
		)
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
		WorkspaceSurface::NotebooksNamespace::WorkspaceSurfaceNotebooksNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
