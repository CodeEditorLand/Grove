//! # VSCode::WindowSurface::Window::Methods::Events::Terminal::OnDidCloseTerminal: Subscribe to terminal-close events
//!
//! ## Contract
//!
//! - Subscribe to terminal-close events.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to terminal-close events.
	pub fn OnDidCloseTerminal(&self) -> Disposable {
		self.Subscribe("onDidCloseTerminal")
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
