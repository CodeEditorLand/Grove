//! # API::VSCode::LanguageSurface::CommentsNamespace::Methods::State::ActiveRegistrationCount: Returns the number of active comment-controller registrations
//!
//! ## Contract
//!
//! - Returns the number of active comment-controller registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceCommentsNamespace {

	/// Returns the number of active comment-controller registrations.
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
		LanguageSurface::CommentsNamespace::LanguageSurfaceCommentsNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
