//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Operations::LocalTerminals: Snapshot the locally tracked terminals
//!
//! ## Contract
//!
//! - Snapshot the locally tracked terminals.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceTerminalNamespace {

	/// Snapshot the locally tracked terminals.
	pub fn LocalTerminals(&self) -> Vec<serde_json::Value> {
		self.terminals
			.read()
			.map(|Terminals| Terminals.clone())
			.unwrap_or_default()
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
