//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Registration::RegisterTerminalProfileProvider: Register a terminal profile provider for `ID`
//!
//! ## Contract
//!
//! - Register a terminal profile provider for `ID`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
		WindowSurface::TerminalNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
