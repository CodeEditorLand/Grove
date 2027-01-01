//! # API::VSCode::WindowSurface::WebviewNamespace::Methods::State::ActiveRegistrationCount: Returns the number of active webview-panel registrations
//!
//! ## Contract
//!
//! - Returns the number of active webview-panel registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWebviewNamespace {

	/// Returns the number of active webview-panel registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
		WindowSurface::WebviewNamespace::WindowSurfaceWebviewNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
