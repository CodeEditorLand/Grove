//! # VSCode::WindowSurface::Window::Methods::Surfaces::CreateQuickPick: Register a quick-pick input surface
//!
//! ## Contract
//!
//! - Register a quick-pick input surface.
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
	/// Register a quick-pick input surface.
	pub fn CreateQuickPick(&self) -> Disposable {
		Registration::Register::Fn(
			&self.store,
			&self.transport,
			"quickPick",
			"quickPick",
			"",
			"window.createQuickPick",
			"window.disposeQuickPick",
			"Window",
			"created quick pick",
			"disposed quick pick",
		)
	}
}
