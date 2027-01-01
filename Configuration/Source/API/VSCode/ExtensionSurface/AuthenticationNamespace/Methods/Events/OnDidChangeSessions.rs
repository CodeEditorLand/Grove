//! # API::VSCode::ExtensionSurface::AuthenticationNamespace::Methods::Events::OnDidChangeSessions: Subscribe to session changes for `ProviderID`
//!
//! ## Contract
//!
//! - Subscribe to session changes for `ProviderID`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceAuthenticationNamespace {

	/// Subscribe to session changes for `ProviderID`.
	pub fn OnDidChangeSessions(&self, ProviderID:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"authenticationEvent",

			ProviderID,

			"",

			"authentication.onDidChangeSessions",

			"authentication.unregisterOnDidChangeSessions",

			"AuthenticationNamespace",

			"subscribed to authentication session changes",

			"unsubscribed from authentication session changes",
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
