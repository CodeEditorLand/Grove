//! # VSCode::CommandSurface::DebugNamespace::Methods::State::ActiveRegistrationCount: Returns the number of active debug configuration provider registrations
//!
//! ## Contract
//!
//! - Returns the number of active debug configuration provider registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Returns the number of active debug configuration provider
	/// registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		CommandSurface::DebugNamespace::CommandSurfaceDebugNamespace,
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
