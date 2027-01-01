//! # VSCode::WindowSurface::Window::Methods::Surfaces::CreateTreeView: Create a tree view for `view_id`
//!
//! ## Contract
//!
//! - Create a tree view for `view_id`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {
	/// Create a tree view for `view_id`.
	pub fn CreateTreeView(&self, view_id: &str) -> Disposable {
		self.CreateTreeViewWithOptions(view_id, serde_json::Value::Null)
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
