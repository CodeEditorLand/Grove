//! # VSCode::WindowSurface::Window::Methods::Events::Terminal::OnDidChangeTerminalShellIntegration: Subscribe to terminal shell-integration changes
//!
//! ## Contract
//!
//! - Subscribe to terminal shell-integration changes.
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
	/// Subscribe to terminal shell-integration changes.
	pub fn OnDidChangeTerminalShellIntegration(&self) -> Disposable {
		self.Subscribe("onDidChangeTerminalShellIntegration")
	}
}
