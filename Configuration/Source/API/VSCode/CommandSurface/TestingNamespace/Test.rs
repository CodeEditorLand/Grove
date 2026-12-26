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

		let Registration = Namespace.RegisterTestController("water", "Water");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Registration.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}

	use std::sync::Arc;

	use serde_json;

	use crate::{
		API::VSCode::{
			CommandSurface::TestingNamespace::Struct as TestingNamespace,
			Contract::{
				Disposable::Struct as Disposable,
				ProviderStore::Struct as ProviderStore,
			},
		},
		Transport::Strategy::Transport::Enum as Transport,
		dev_log,
	};
}
