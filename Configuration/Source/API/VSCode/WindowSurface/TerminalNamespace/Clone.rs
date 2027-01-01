//! # API::VSCode::WindowSurface::TerminalNamespace::Clone: clone shares the namespace state
//!
//! ## Contract
//!
//! - clone shares the namespace state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Clone for WindowSurfaceTerminalNamespace {
	fn clone(&self) -> Self {
		Self {
			store: Arc::clone(&self.store),

			terminals: Arc::clone(&self.terminals),

			transport: self.transport.clone(),
		}
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use super::WindowSurfaceTerminalNamespace;
use crate::{
	API::VSCode::Contract::{
		Disposable::ContractDisposable as Disposable,
		ProviderStore::ContractProviderStore as ProviderStore,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
