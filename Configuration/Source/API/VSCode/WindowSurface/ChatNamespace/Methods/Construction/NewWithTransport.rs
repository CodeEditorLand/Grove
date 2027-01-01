//! # API::VSCode::WindowSurface::ChatNamespace::Methods::Construction::NewWithTransport: Create a new ChatNamespace wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a new ChatNamespace wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceChatNamespace {
	/// Create a new ChatNamespace wired to a Mountain transport.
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
		WindowSurface::ChatNamespace::WindowSurfaceChatNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
