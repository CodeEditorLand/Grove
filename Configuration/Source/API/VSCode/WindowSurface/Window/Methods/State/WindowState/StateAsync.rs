//! # VSCode::WindowSurface::Window::Methods::State::WindowState::StateAsync: Fetch window state from the native host and cache it
//!
//! ## Contract
//!
//! - Fetch window state from the native host and cache it.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Fetch window state from the native host and cache it.
	///
	/// Probes `nativeHost:isFullScreen` and `nativeHost:isMaximized`; a
	/// missing reply leaves the corresponding flag `false`.
	pub async fn StateAsync(&self) -> Result<serde_json::Value, String> {
		let State = serde_json::json!({
			"active": true,
			"focused": true,
			"isFullScreen": self
			.Request("nativeHost:isFullScreen", serde_json::json!({}))
			.await?
				.and_then(|Value| Value.as_bool())
				.unwrap_or(false),
			"isMaximized": self
			.Request("nativeHost:isMaximized", serde_json::json!({}))
			.await?
				.and_then(|Value| Value.as_bool())
				.unwrap_or(false),
		});

		self.PrimeWindowState(State.clone());

		Ok(State)
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		WindowSurface::{
			OutputChannel::WindowSurfaceOutputChannel as OutputChannel,
			TerminalNamespace::WindowSurfaceTerminalNamespace as TerminalNamespace,
			WebviewNamespace::WindowSurfaceWebviewNamespace as WebviewNamespace,
			Window::WindowSurfaceWindow,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
