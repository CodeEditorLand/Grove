//! # API::VSCode::WindowSurface::WebviewNamespace::Methods::Construction::NewWithTransport: Create a new WebviewNamespace wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a new WebviewNamespace wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWebviewNamespace {
	/// Create a new WebviewNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport: Arc<Transport>) -> Self {
		Self {
			store: Arc::new(ProviderStore::default()),

			transport: Some(transport),
		}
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
		WindowSurface::WebviewNamespace::WindowSurfaceWebviewNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
