//! # API::VSCode::LanguageSurface::LmNamespace::Test: namespace tests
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
	fn RegisterChatModelProviderStoresAndDisposes() {
		let Namespace = LmNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Registration =
			Namespace.RegisterChatModelProvider("water", "Water");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Registration.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}

	use std::sync::Arc;

	use serde_json;

	use crate::{
		API::VSCode::{
			Contract::{
				Disposable::Struct as Disposable,
				ProviderStore::Struct as ProviderStore,
			},
			LanguageSurface::LmNamespace::Struct as LmNamespace,
		},
		Transport::Strategy::Transport::Enum as Transport,
		dev_log,
	};
}
