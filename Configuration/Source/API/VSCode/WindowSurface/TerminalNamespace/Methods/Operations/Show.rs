//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Operations::Show: show a terminal handle, updating local state and forwarding `terminal:show` when a transport is wired
//!
//! ## Contract
//!
//! - show a terminal handle, updating local state and forwarding
//!   `terminal:show` when a transport is wired.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceTerminalNamespace {
	/// Show a terminal handle, updating local state and forwarding
	/// `terminal:show` when a transport is wired.
	pub async fn Show(
		&self,

		handle: u32,

		preserve_focus: bool,
	) -> Result<(), String> {
		self.UpdateLocalTerminal(handle, |Object| {
			let _ =
				Object.insert("visible".to_string(), serde_json::json!(true));
		});

		if self.transport.is_some() {
			self.Request(
				"terminal:show",
				serde_json::json!([handle, preserve_focus]),
			)
			.await?;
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
