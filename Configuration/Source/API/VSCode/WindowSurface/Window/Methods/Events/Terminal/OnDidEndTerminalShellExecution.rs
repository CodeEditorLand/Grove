//! # VSCode::WindowSurface::Window::Methods::Events::Terminal::OnDidEndTerminalShellExecution: Subscribe to terminal shell-execution ends
//!
//! ## Contract
//!
//! - Subscribe to terminal shell-execution ends.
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
	/// Subscribe to terminal shell-execution ends.
	pub fn OnDidEndTerminalShellExecution(&self) -> Disposable {
		self.Subscribe("onDidEndTerminalShellExecution")
	}
}
