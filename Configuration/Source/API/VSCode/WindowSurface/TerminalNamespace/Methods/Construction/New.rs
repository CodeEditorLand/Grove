//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Construction::New: Create a new TerminalNamespace instance (local storage only)
//!
//! ## Contract
//!
//! - Create a new TerminalNamespace instance (local storage only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceTerminalNamespace {
	/// Create a new TerminalNamespace instance (local storage only).
	pub fn new() -> Self {
		Self {
			store: Arc::new(ProviderStore::default()),

			terminals: Arc::new(RwLock::new(Vec::new())),

			transport: None,
		}
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
		WindowSurface::TerminalNamespace::WindowSurfaceTerminalNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
