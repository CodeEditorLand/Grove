//! # API::VSCode::WorkspaceSurface::NotebooksNamespace::Methods::Registration::CreateRendererMessaging: Create renderer messaging for `ID`
//!
//! ## Contract
//!
//! - Create renderer messaging for `ID`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceNotebooksNamespace {

	/// Create renderer messaging for `ID`.
	pub fn CreateRendererMessaging(&self, ID:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"notebookRendererMessaging",

			ID,

			"",

			"notebooks.createRendererMessaging",

			"notebooks.disposeRendererMessaging",

			"NotebooksNamespace",

			"created notebook renderer messaging",

			"disposed notebook renderer messaging",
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
