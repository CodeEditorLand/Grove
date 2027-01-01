//! # API::VSCode::WorkspaceSurface::NotebooksNamespace::Methods::Registration::CreateNotebookControllerDetectionTask: Create a notebook controller detection task
//!
//! ## Contract
//!
//! - Create a notebook controller detection task.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceNotebooksNamespace {
	/// Create a notebook controller detection task.
	pub fn CreateNotebookControllerDetectionTask(
		&self,

		ID: &str,
	) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,
			&self.transport,
			"notebookControllerDetectionTask",
			ID,
			"",
			"notebooks.createNotebookControllerDetectionTask",
			"notebooks.disposeNotebookControllerDetectionTask",
			"NotebooksNamespace",
			"created notebook controller detection task",
			"disposed notebook controller detection task",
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
