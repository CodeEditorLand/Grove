//! # VSCode::WindowSurface::Window::Methods::Events::General::OnDidChangeActiveColorTheme: Subscribe to active color-theme changes
//!
//! ## Contract
//!
//! - Subscribe to active color-theme changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to active color-theme changes.
	pub fn OnDidChangeActiveColorTheme(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveColorTheme")
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
			Registration,
		},
		WindowSurface::{
			OutputChannel::Struct as OutputChannel,
			TerminalNamespace::Struct as TerminalNamespace,
			WebviewNamespace::Struct as WebviewNamespace,
			Window::Struct,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
};
