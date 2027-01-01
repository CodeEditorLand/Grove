//! # API::VSCode::LanguageSurface::SCMNamespace::Methods::Construction::NewWithTransport: Create a new SCMNamespace wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a new SCMNamespace wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceSCMNamespace {
	/// Create a new SCMNamespace wired to a Mountain transport.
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
		LanguageSurface::SCMNamespace::LanguageSurfaceSCMNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
