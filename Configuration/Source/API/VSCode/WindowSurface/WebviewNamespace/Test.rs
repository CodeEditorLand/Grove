//! # API::VSCode::WindowSurface::WebviewNamespace::Test: namespace tests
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
	fn CreateWebviewPanelStoresAndDisposes() {
		let Namespace = WebviewNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Registration = Namespace.CreateWebviewPanel("water", "Water");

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
			WindowSurface::WebviewNamespace::Struct as WebviewNamespace,
		},
		Transport::Strategy::Transport::Enum as Transport,
		dev_log,
	};
}
