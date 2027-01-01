//! # API::VSCode::LanguageSurface::SCMNamespace::Methods::State::ActiveRegistrationCount: Returns the number of active source-control registrations
//!
//! ## Contract
//!
//! - Returns the number of active source-control registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceSCMNamespace {

	/// Returns the number of active source-control registrations.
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
		LanguageSurface::SCMNamespace::LanguageSurfaceSCMNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
