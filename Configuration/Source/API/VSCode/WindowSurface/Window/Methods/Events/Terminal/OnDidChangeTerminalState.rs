//! # VSCode::WindowSurface::Window::Methods::Events::Terminal::OnDidChangeTerminalState: Subscribe to terminal state changes
//!
//! ## Contract
//!
//! - Subscribe to terminal state changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to terminal state changes.
	pub fn OnDidChangeTerminalState(&self) -> Disposable {
		self.Subscribe("onDidChangeTerminalState")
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
