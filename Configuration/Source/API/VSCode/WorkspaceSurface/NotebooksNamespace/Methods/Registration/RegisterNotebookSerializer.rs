//! # API::VSCode::WorkspaceSurface::NotebooksNamespace::Methods::Registration::RegisterNotebookSerializer: Register a notebook serializer with `ID` and `Label`; returns a
//!
//! ## Contract
//!
//! - Register a notebook serializer with `ID` and `Label`; returns a.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceNotebooksNamespace {

	/// Register a notebook serializer with `ID` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards the disposal.
	pub fn RegisterNotebookSerializer(
		&self,

		ID:&str,

		Label:&str,
	) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"notebooks",

			ID,

			Label,

			"notebooks.registerNotebookSerializer",

			"notebooks.disposeNotebookSerializer",

			"NotebooksNamespace",

			"registered notebook serializer",

			"disposed notebook serializer",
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
