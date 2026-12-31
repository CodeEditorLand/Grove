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

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Namespace.RegisterChatParticipant("water", "Water").dispose();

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
			WindowSurface::ChatNamespace::WindowSurfaceChatNamespace as ChatNamespace,
		},
		Transport::Strategy::Transport::StrategyTransport as Transport,
		dev_log,
	};
}
