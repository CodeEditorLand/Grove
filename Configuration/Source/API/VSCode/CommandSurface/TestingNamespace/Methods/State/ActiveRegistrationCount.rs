//! # API::VSCode::CommandSurface::TestingNamespace::Methods::State::ActiveRegistrationCount: Returns the number of active test-controller registrations
//!
//! ## Contract
//!
//! - Returns the number of active test-controller registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Returns the number of active test-controller registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::{
		CommandSurface::TestingNamespace::Struct,
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
