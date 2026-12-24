//! # VSCode::WindowSurface::Window::Methods::Registration::RegisterTreeDataProvider: Register a tree data provider for `view_id`
//!
//! ## Contract
//!
//! - Register a tree data provider for `view_id`.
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
	/// Register a tree data provider for `view_id`.
	pub fn RegisterTreeDataProvider(&self, view_id:&str) -> Disposable {
		Registration::Register::Fn(
			&self.store,
			&self.transport,
			"treeDataProvider",
			view_id,
			"",
			"window.registerTreeDataProvider",
			"window.unregisterTreeDataProvider",
			"Window",
			"registered tree data provider",
			"unregistered tree data provider",
		)
	}
}
