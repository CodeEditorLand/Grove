//! # VSCode::CommandSurface::DebugNamespace::Methods::Construction::New: Create a new DebugNamespace instance (local storage only)
//!
//! ## Contract
//!
//! - Create a new DebugNamespace instance (local storage only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {
	/// Create a new DebugNamespace instance (local storage only).
	pub fn new() -> Self {
		Self {
			breakpoints: Arc::new(RwLock::new(Vec::new())),

			store: Arc::new(ProviderStore::default()),

			transport: None,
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
