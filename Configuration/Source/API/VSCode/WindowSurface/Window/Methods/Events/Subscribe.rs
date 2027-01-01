//! # VSCode::WindowSurface::Window::Methods::Events::Subscribe: Register one `window.<event>` subscription
//!
//! ## Contract
//!
//! - Register one `window.<event>` subscription.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Register one `window.<event>` subscription.
	pub(in crate::API::VSCode::WindowSurface::Window) fn Subscribe(
		&self,

		event:&str,
	) -> Disposable {
		let Method = format!("window.{}", event);

		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"windowEvent",

			event,

			"",

			&Method,

			"window.unregisterEvent",

			"Window",

			"subscribed to window event",

			"unsubscribed from window event",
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
