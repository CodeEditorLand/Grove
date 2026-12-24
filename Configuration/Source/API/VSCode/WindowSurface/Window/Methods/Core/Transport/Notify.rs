//! # VSCode::WindowSurface::Window::Methods::Core::Transport::Notify: Forward one notification without blocking the caller
//!
//! ## Contract
//!
//! - Forward one notification without blocking the caller.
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
	/// Forward one notification without blocking the caller.
	pub(in crate::API::VSCode::WindowSurface::Window) fn Notify(&self, method:&str, parameters:serde_json::Value) {
		if let Some(t) = &self.transport {
			Self::Send(t, method, parameters);
		}
	}
}
