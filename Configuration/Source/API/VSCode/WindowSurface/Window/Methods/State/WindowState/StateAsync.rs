//! # VSCode::WindowSurface::Window::Methods::State::WindowState::StateAsync: Fetch window state from the native host and cache it
//!
//! ## Contract
//!
//! - Fetch window state from the native host and cache it.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Fetch window state from the native host and cache it.
	///
	/// Probes `nativeHost:isFullScreen` and `nativeHost:isMaximized`; a
	/// missing reply leaves the corresponding flag `false`.
	pub async fn StateAsync(&self) -> Result<serde_json::Value, String> {
		let FullScreen = self
			.Request("nativeHost:isFullScreen", serde_json::json!({}))
			.await?;

		let Maximized = self
			.Request("nativeHost:isMaximized", serde_json::json!({}))
			.await?;

		let State = serde_json::json!({
			"active": true,
			"focused": true,
			"isFullScreen": FullScreen
				.and_then(|Value| Value.as_bool())
				.unwrap_or(false),
			"isMaximized": Maximized
				.and_then(|Value| Value.as_bool())
				.unwrap_or(false),
		});

		self.PrimeWindowState(State.clone());

		Ok(State)
	}
}

use crate::API::VSCode::WindowSurface::Window::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::Transport::Strategy::Transport::Enum as Transport;
use crate::API::VSCode::{
	Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore, Registration},
	WindowSurface::{
		OutputChannel::Struct as OutputChannel,
		TerminalNamespace::Struct as TerminalNamespace,
		WebviewNamespace::Struct as WebviewNamespace,
	},
};
