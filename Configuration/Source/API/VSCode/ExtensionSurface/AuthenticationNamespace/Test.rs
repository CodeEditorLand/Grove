//! # API::VSCode::ExtensionSurface::AuthenticationNamespace::Test: namespace tests
//!
//! ## Contract
//!
//! - namespace tests.
//!
//! ## Limits
//!
//! - See the item contract below for details.

#[cfg(test)]
mod Test {
	#[test]
	fn RegisterAuthenticationProviderStoresAndDisposes() {
		let Namespace = AuthenticationNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Namespace.RegisterAuthenticationProvider("water", "Water").dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}

	use std::sync::Arc;

	use serde_json;

	use crate::{
		API::VSCode::{
			Contract::{
				Disposable::ContractDisposable as Disposable,
				ProviderStore::ContractProviderStore as ProviderStore,
			},
			ExtensionSurface::AuthenticationNamespace::ExtensionSurfaceAuthenticationNamespace as AuthenticationNamespace,
		},
		Transport::Strategy::Transport::StrategyTransport as Transport,
		dev_log,
	};
}
