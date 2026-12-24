//! # VSCode::WindowSurface::Window::Methods::Events::General::OnDidChangeWindowState: Subscribe to window state changes
//!
//! ## Contract
//!
//! - Subscribe to window state changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to window state changes.
	pub fn OnDidChangeWindowState(&self) -> Disposable {
		self.Subscribe("onDidChangeWindowState")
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
