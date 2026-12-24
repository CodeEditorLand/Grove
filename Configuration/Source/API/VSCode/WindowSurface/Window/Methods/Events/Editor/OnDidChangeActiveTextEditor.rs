//! # VSCode::WindowSurface::Window::Methods::Events::Editor::OnDidChangeActiveTextEditor: Subscribe to active text-editor changes
//!
//! ## Contract
//!
//! - Subscribe to active text-editor changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to active text-editor changes.
	pub fn OnDidChangeActiveTextEditor(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveTextEditor")
	}
}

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
