//! # API::VSCode::ExtensionSurface::AuthenticationNamespace::Methods::State::ActiveRegistrationCount: Returns the number of active authentication-provider registrations
//!
//! ## Contract
//!
//! - Returns the number of active authentication-provider registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceAuthenticationNamespace {

	/// Returns the number of active authentication-provider registrations.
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
		ExtensionSurface::AuthenticationNamespace::ExtensionSurfaceAuthenticationNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
