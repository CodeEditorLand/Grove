//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Registration::RegisterTerminalLinkProvider: Register a terminal link provider
//!
//! ## Contract
//!
//! - Register a terminal link provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceTerminalNamespace {

	/// Register a terminal link provider.
	pub fn RegisterTerminalLinkProvider(&self, ID:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"terminalLinkProvider",

			ID,

			"",

			"terminal.registerTerminalLinkProvider",

			"terminal.unregisterTerminalLinkProvider",

			"TerminalNamespace",

			"registered terminal link provider",

			"unregistered terminal link provider",
		)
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
