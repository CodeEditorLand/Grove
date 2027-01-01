//! # API::VSCode::WindowSurface::WebviewNamespace::Methods::Construction::New: Create a new WebviewNamespace instance (local storage only)
//!
//! ## Contract
//!
//! - Create a new WebviewNamespace instance (local storage only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWebviewNamespace {
	/// Create a new WebviewNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store: Arc::new(ProviderStore::default()), transport: None }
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
