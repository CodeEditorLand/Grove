//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Registration::RegisterTerminalProfileProvider: Register a terminal profile provider for `ID`
//!
//! ## Contract
//!
//! - Register a terminal profile provider for `ID`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceTerminalNamespace {

	/// Register a terminal profile provider for `ID`.
	pub fn RegisterTerminalProfileProvider(&self, ID:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"terminalProfileProvider",

			ID,

			"",

			"terminal.registerTerminalProfileProvider",

			"terminal.unregisterTerminalProfileProvider",

			"TerminalNamespace",

			"registered terminal profile provider",

			"unregistered terminal profile provider",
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
