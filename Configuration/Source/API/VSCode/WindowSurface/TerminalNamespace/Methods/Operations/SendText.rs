//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Operations::SendText: send text to a terminal handle, updating local state and forwarding `terminal:sendText` when a transport is wired
//!
//! ## Contract
//!
//! - send text to a terminal handle, updating local state and forwarding
//!   `terminal:sendText` when a transport is wired.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceTerminalNamespace {
	/// Send text to a terminal handle, updating local state and forwarding
	/// `terminal:sendText` when a transport is wired.
	pub async fn SendText(
		&self,

		handle: u32,

		text: &str,
	) -> Result<(), String> {
		let Text = text.to_string();

		self.UpdateLocalTerminal(handle, |Object| {
			let _ =
				Object.insert("lastText".to_string(), serde_json::json!(Text));
		});

		if self.transport.is_some() {
			self.Request(
				"terminal:sendText",
				serde_json::json!([handle, text]),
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
