//! # API::VSCode::CommandSurface::TestingNamespace::Methods::State::ActiveRegistrationCount: Returns the number of active test-controller registrations
//!
//! ## Contract
//!
//! - Returns the number of active test-controller registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceTestingNamespace {

	/// Returns the number of active test-controller registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::{
		CommandSurface::TestingNamespace::CommandSurfaceTestingNamespace,
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
