//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Registration::RegisterTerminalLinkProvider: Register a terminal link provider
//!
//! ## Contract
//!
//! - Register a terminal link provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WindowSurface::TerminalNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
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
