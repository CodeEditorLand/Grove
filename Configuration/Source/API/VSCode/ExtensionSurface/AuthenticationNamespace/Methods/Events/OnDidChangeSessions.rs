//! # API::VSCode::ExtensionSurface::AuthenticationNamespace::Methods::Events::OnDidChangeSessions: Subscribe to session changes for `ProviderID`
//!
//! ## Contract
//!
//! - Subscribe to session changes for `ProviderID`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
		ExtensionSurface::AuthenticationNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
