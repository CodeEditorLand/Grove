//! # API::VSCode::WorkspaceSurface::NotebooksNamespace::Methods::Registration::CreateNotebookControllerDetectionTask: Create a notebook controller detection task
//!
//! ## Contract
//!
//! - Create a notebook controller detection task.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Create a notebook controller detection task.
	pub fn CreateNotebookControllerDetectionTask(&self, ID:&str) -> Disposable {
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
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
		WorkspaceSurface::NotebooksNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
