//! # VSCode::WindowSurface::Window::Methods::Core::Transport::Notify: Forward one notification without blocking the caller
//!
//! ## Contract
//!
//! - Forward one notification without blocking the caller.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {
	/// Forward one notification without blocking the caller.
	pub(in crate::API::VSCode::WindowSurface::Window) fn Notify(
		&self,

		method: &str,

		parameters: serde_json::Value,
	) {
		if let Some(t) = &self.transport {
			Self::Send(t, method, parameters);
		}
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
