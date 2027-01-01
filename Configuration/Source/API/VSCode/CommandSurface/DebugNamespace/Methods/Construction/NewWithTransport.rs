//! # VSCode::CommandSurface::DebugNamespace::Methods::Construction::NewWithTransport: Create a new DebugNamespace wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a new DebugNamespace wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {
	/// Create a new DebugNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport: Arc<Transport>) -> Self {
		Self {
			breakpoints: Arc::new(RwLock::new(Vec::new())),

			store: Arc::new(ProviderStore::default()),

			transport: Some(transport),
		}
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		CommandSurface::DebugNamespace::CommandSurfaceDebugNamespace,
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
