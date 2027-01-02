//! # API::VSCode::ExtensionSurface::AuthenticationNamespace::Methods::Registration::RegisterAuthenticationProvider: register an authentication provider with `ID` and `Label`; returns a `Disposable` that removes the registration and forwards disposal
//!
//! ## Contract
//!
//! - register an authentication provider with `ID` and `Label`; returns a
//!   `Disposable` that removes the registration and forwards disposal.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceAuthenticationNamespace {
	/// Register an authentication provider with `ID` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards disposal.
	pub fn RegisterAuthenticationProvider(
		&self,

		ID: &str,

		Label: &str,
	) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,
			&self.transport,
			"authentication",
			ID,
			Label,
			"authentication.registerAuthenticationProvider",
			"authentication.unregisterAuthenticationProvider",
			"AuthenticationNamespace",
			"registered authentication provider",
			"unregistered authentication provider",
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
		ExtensionSurface::AuthenticationNamespace::ExtensionSurfaceAuthenticationNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
