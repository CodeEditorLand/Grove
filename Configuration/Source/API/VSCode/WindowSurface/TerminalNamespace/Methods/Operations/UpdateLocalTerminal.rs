//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Operations::UpdateLocalTerminal: Update one local terminal record by its provider handle
//!
//! ## Contract
//!
//! - Update one local terminal record by its provider handle.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Update one local terminal record by its provider handle.
	pub(in crate::API::VSCode::WindowSurface::TerminalNamespace) fn UpdateLocalTerminal(
		&self,

		handle:u32,

		update:impl FnOnce(&mut serde_json::Map<String, serde_json::Value>),
	) {
		let Ok(mut Terminals) = self.terminals.write() else {
			return;
		};

		if let Some(Terminal) = Terminals.iter_mut().find(|Terminal| {
			Terminal
				.get("handle")
				.and_then(serde_json::Value::as_u64)
				.map(|Value| Value == u64::from(handle))
				.unwrap_or(false)
		}) {
			if let Some(Object) = Terminal.as_object_mut() {
				update(Object);
			}
		}
	}
}

use crate::API::VSCode::WindowSurface::TerminalNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
