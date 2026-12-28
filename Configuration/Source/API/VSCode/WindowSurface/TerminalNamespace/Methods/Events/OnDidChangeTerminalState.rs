//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Events::OnDidChangeTerminalState: Subscribe to terminal state changes
//!
//! ## Contract
//!
//! - Subscribe to terminal state changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to terminal state changes.
	pub fn OnDidChangeTerminalState(&self) -> Disposable {
		self.Subscribe("onDidChangeTerminalState")
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
		WindowSurface::TerminalNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
