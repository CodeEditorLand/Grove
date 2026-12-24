//! # VSCode::WindowSurface::Window::Methods::Events::Terminal::OnDidOpenTerminal: Subscribe to terminal-open events
//!
//! ## Contract
//!
//! - Subscribe to terminal-open events.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to terminal-open events.
	pub fn OnDidOpenTerminal(&self) -> Disposable {
		self.Subscribe("onDidOpenTerminal")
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
