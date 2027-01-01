//! # VSCode::WindowSurface::Window::Methods::Core::Construction::NewWithTransport: Create a Window instance with a transport for notification forwarding
//!
//! ## Contract
//!
//! - Create a Window instance with a transport for notification forwarding
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {
	/// Create a Window instance with a transport for notification forwarding
	pub fn NewWithTransport(transport: Arc<Transport>) -> Self {
		Self {
			active_editor: Arc::new(RwLock::new(None)),

			color_theme: Arc::new(RwLock::new(serde_json::json!({
				"id": "Default Dark Modern",
				"kind": 2,
				"kindName": "dark",
				"label": "Default Dark Modern",
				"semanticHighlighting": false,
				"type": 2,
			}))),

			store: Arc::new(ProviderStore::default()),

			transport: Some(transport),

			visible_editors: Arc::new(RwLock::new(Vec::new())),

			window_state: Arc::new(RwLock::new(serde_json::json!({
				"active": true,
				"focused": true,
				"isFullScreen": false,
				"isMaximized": false,
			}))),
		}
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
