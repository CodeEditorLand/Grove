//! # VSCode::WindowSurface::Window::Methods::Events::Terminal::OnDidStartTerminalShellExecution: Subscribe to terminal shell-execution starts
//!
//! ## Contract
//!
//! - Subscribe to terminal shell-execution starts.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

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
