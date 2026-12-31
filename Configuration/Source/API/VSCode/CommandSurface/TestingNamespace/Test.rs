//! # API::VSCode::CommandSurface::TestingNamespace::Test: namespace tests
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
	fn RegisterTestControllerStoresAndDisposes() {
		let Namespace = TestingNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Namespace.RegisterTestController("water", "Water").dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}

	use std::sync::Arc;

	use serde_json;

	use crate::{
		API::VSCode::{
			CommandSurface::TestingNamespace::CommandSurfaceTestingNamespace as TestingNamespace,
			Contract::{
				Disposable::ContractDisposable as Disposable,
				ProviderStore::ContractProviderStore as ProviderStore,
			},
		},
		Transport::Strategy::Transport::StrategyTransport as Transport,
		dev_log,
	};
}
