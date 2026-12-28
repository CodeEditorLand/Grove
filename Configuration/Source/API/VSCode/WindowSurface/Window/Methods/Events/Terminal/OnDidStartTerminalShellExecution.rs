//! # VSCode::WindowSurface::Window::Methods::Events::Terminal::OnDidStartTerminalShellExecution: Subscribe to terminal shell-execution starts
//!
//! ## Contract
//!
//! - Subscribe to terminal shell-execution starts.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to terminal shell-execution starts.
	pub fn OnDidStartTerminalShellExecution(&self) -> Disposable {
		self.Subscribe("onDidStartTerminalShellExecution")
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
			Registration,
		},
		WindowSurface::{
			OutputChannel::Struct as OutputChannel,
			TerminalNamespace::Struct as TerminalNamespace,
			WebviewNamespace::Struct as WebviewNamespace,
			Window::Struct,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
};
