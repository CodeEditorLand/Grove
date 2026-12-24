//! # VSCode::WindowSurface::Window::Methods::Surfaces::CreateInputBox: Register an input-box surface
//!
//! ## Contract
//!
//! - Register an input-box surface.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Register an input-box surface.
	pub fn CreateInputBox(&self) -> Disposable {
		Registration::Register::Fn(
			&self.store,
			&self.transport,
			"inputBox",
			"inputBox",
			"",
			"window.createInputBox",
			"window.disposeInputBox",
			"Window",
			"created input box",
			"disposed input box",
		)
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
