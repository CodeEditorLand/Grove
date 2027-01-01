//! # API::VSCode::LanguageSurface::CommentsNamespace::Methods::Construction::New: Create a new CommentsNamespace instance (local storage only)
//!
//! ## Contract
//!
//! - Create a new CommentsNamespace instance (local storage only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceCommentsNamespace {
	/// Create a new CommentsNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store: Arc::new(ProviderStore::default()), transport: None }
	}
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
