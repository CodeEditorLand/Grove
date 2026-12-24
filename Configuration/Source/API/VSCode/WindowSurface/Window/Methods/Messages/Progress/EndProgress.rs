//! # VSCode::WindowSurface::Window::Methods::Messages::Progress::EndProgress: End a progress id (`progress:end`)
//!
//! ## Contract
//!
//! - End a progress id (`progress:end`).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// End a progress id (`progress:end`).
	pub fn EndProgress(&self, id:&str) -> Result<(), String> {
		self.Notify("progress:end", serde_json::json!([id]));

		Ok(())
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
