//! # API::VSCode::WindowSurface::ChatNamespace::Methods::Construction::New: Create a new ChatNamespace instance (local storage only)
//!
//! ## Contract
//!
//! - Create a new ChatNamespace instance (local storage only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceChatNamespace {
	/// Create a new ChatNamespace instance (local storage only).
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
		WindowSurface::ChatNamespace::WindowSurfaceChatNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
