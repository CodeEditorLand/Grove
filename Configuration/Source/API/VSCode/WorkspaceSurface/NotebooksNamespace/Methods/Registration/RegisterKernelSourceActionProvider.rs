//! # API::VSCode::WorkspaceSurface::NotebooksNamespace::Methods::Registration::RegisterKernelSourceActionProvider: Register a kernel source action provider
//!
//! ## Contract
//!
//! - Register a kernel source action provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
		WorkspaceSurface::NotebooksNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
