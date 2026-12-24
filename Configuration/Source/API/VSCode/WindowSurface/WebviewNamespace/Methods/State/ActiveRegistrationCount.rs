//! # API::VSCode::WindowSurface::WebviewNamespace::Methods::State::ActiveRegistrationCount: Returns the number of active webview-panel registrations
//!
//! ## Contract
//!
//! - Returns the number of active webview-panel registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Returns the number of active webview-panel registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
}

use crate::API::VSCode::WindowSurface::WebviewNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
