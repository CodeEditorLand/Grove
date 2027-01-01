//! # API::VSCode::WindowSurface::ChatNamespace::Methods::State::ActiveRegistrationCount: Returns the number of active chat-participant registrations
//!
//! ## Contract
//!
//! - Returns the number of active chat-participant registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceChatNamespace {

	/// Returns the number of active chat-participant registrations.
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
		WindowSurface::ChatNamespace::WindowSurfaceChatNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
