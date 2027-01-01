//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Events::OnDidChangeTerminalState: Subscribe to terminal state changes
//!
//! ## Contract
//!
//! - Subscribe to terminal state changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceTerminalNamespace {

	/// Subscribe to terminal state changes.
	pub fn OnDidChangeTerminalState(&self) -> Disposable {
		self.Subscribe("onDidChangeTerminalState")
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
