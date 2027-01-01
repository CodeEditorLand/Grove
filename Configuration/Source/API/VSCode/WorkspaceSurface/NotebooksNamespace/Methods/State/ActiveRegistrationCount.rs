//! # API::VSCode::WorkspaceSurface::NotebooksNamespace::Methods::State::ActiveRegistrationCount: Returns the number of active notebook-serializer registrations
//!
//! ## Contract
//!
//! - Returns the number of active notebook-serializer registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceNotebooksNamespace {

	/// Returns the number of active notebook-serializer registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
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
