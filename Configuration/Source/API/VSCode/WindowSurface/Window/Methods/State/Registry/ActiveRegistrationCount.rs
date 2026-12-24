//! # VSCode::WindowSurface::Window::Methods::State::Registry::ActiveRegistrationCount: Number of active window-level registrations
//!
//! ## Contract
//!
//! - Number of active window-level registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Number of active window-level registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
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
