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

		let Handle = Namespace.CreateWebviewPanel("water", "Water");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Handle.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}

	use crate::API::VSCode::WindowSurface::WebviewNamespace::Struct as WebviewNamespace;
	use std::sync::Arc;

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
}
