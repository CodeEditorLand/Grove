//! # API::VSCode::LanguageSurface::CommentsNamespace::Methods::Construction::NewWithTransport: Create a new CommentsNamespace wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a new CommentsNamespace wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceCommentsNamespace {
	/// Create a new CommentsNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport: Arc<Transport>) -> Self {
		Self {
			store: Arc::new(ProviderStore::default()),

			transport: Some(transport),
		}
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
