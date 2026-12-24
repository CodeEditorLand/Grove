//! # VSCode::WindowSurface::Window::Methods::Events::Subscribe: Register one `window.<event>` subscription
//!
//! ## Contract
//!
//! - Register one `window.<event>` subscription.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

impl Struct {
	/// Register one `window.<event>` subscription.
	pub(in crate::API::VSCode::WindowSurface::Window) fn Subscribe(&self, event:&str) -> Disposable {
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
