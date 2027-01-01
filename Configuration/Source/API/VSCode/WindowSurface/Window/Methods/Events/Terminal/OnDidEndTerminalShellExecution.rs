//! # VSCode::WindowSurface::Window::Methods::Events::Terminal::OnDidEndTerminalShellExecution: Subscribe to terminal shell-execution ends
//!
//! ## Contract
//!
//! - Subscribe to terminal shell-execution ends.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {

	/// Subscribe to terminal shell-execution ends.
	pub fn OnDidEndTerminalShellExecution(&self) -> Disposable {
		self.Subscribe("onDidEndTerminalShellExecution")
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
