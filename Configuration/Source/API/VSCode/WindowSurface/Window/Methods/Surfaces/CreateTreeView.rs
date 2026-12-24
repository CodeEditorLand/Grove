//! # VSCode::WindowSurface::Window::Methods::Surfaces::CreateTreeView: Create a tree view for `view_id`
//!
//! ## Contract
//!
//! - Create a tree view for `view_id`.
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
	/// Create a tree view for `view_id`.
	pub fn CreateTreeView(&self, view_id:&str) -> Disposable {
		self.CreateTreeViewWithOptions(view_id, serde_json::Value::Null)
	}
}
