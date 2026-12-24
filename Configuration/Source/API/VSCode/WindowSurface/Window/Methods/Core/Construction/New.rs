//! # VSCode::WindowSurface::Window::Methods::Core::Construction::New: Create a new Window instance
//!
//! ## Contract
//!
//! - Create a new Window instance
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
	/// Create a new Window instance
	pub fn new() -> Self {
		Self {
			active_editor:Arc::new(RwLock::new(None)),

			color_theme:Arc::new(RwLock::new(serde_json::json!({
				"id": "Default Dark Modern",
				"kind": 2,
				"kindName": "dark",
				"label": "Default Dark Modern",
				"semanticHighlighting": false,
				"type": 2,
			}))),

			store:Arc::new(ProviderStore::default()),

			transport:None,

			visible_editors:Arc::new(RwLock::new(Vec::new())),

			window_state:Arc::new(RwLock::new(serde_json::json!({
				"active": true,
				"focused": true,
				"isFullScreen": false,
				"isMaximized": false,
			}))),
		}
	}
}
