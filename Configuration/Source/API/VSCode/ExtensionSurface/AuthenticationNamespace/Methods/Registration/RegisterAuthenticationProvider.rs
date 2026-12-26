//! # API::VSCode::ExtensionSurface::AuthenticationNamespace::Methods::Registration::RegisterAuthenticationProvider: Register an authentication provider with `ID` and `Label`; returns a
//!
//! ## Contract
//!
//! - Register an authentication provider with `ID` and `Label`; returns a.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register an authentication provider with `ID` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards disposal.
	pub fn RegisterAuthenticationProvider(
		&self,

		ID:&str,

		Label:&str,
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
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
		ExtensionSurface::AuthenticationNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
