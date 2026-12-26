//! # API::VSCode::WindowSurface::ChatNamespace::Test: namespace tests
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
	fn RegisterChatParticipantStoresAndDisposes() {
		let Namespace = ChatNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Registration = Namespace.RegisterChatParticipant("water", "Water");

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
			WindowSurface::ChatNamespace::Struct as ChatNamespace,
		},
		Transport::Strategy::Transport::Enum as Transport,
		dev_log,
	};
}
