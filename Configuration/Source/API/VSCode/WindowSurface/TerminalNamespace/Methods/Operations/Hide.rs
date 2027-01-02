//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Operations::Hide: hide a terminal handle, updating local state and forwarding `terminal:hide` when a transport is wired
//!
//! ## Contract
//!
//! - hide a terminal handle, updating local state and forwarding
//!   `terminal:hide` when a transport is wired.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceTerminalNamespace {
	/// Hide a terminal handle, updating local state and forwarding
	/// `terminal:hide` when a transport is wired.
	pub async fn Hide(&self, handle: u32) -> Result<(), String> {
		self.UpdateLocalTerminal(handle, |Object| {
			let _ =
				Object.insert("visible".to_string(), serde_json::json!(false));
		});

		if self.transport.is_some() {
			self.Request("terminal:hide", serde_json::json!([handle])).await?;
		}

		Ok(())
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
