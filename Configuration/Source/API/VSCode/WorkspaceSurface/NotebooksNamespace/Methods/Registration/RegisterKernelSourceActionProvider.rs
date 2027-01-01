//! # API::VSCode::WorkspaceSurface::NotebooksNamespace::Methods::Registration::RegisterKernelSourceActionProvider: Register a kernel source action provider
//!
//! ## Contract
//!
//! - Register a kernel source action provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceNotebooksNamespace {

	/// Register a kernel source action provider.
	pub fn RegisterKernelSourceActionProvider(&self, ID:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"notebookKernelSourceActionProvider",

			ID,

			"",

			"notebooks.registerKernelSourceActionProvider",

			"notebooks.unregisterKernelSourceActionProvider",

			"NotebooksNamespace",

			"registered kernel source action provider",

			"unregistered kernel source action provider",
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
