//! # API::VSCode::CommandSurface::TestingNamespace::Methods::Construction::New: Create a new TestingNamespace instance (local storage only)
//!
//! ## Contract
//!
//! - Create a new TestingNamespace instance (local storage only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceTestingNamespace {
	/// Create a new TestingNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store: Arc::new(ProviderStore::default()), transport: None }
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::{
		CommandSurface::TestingNamespace::CommandSurfaceTestingNamespace,
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
