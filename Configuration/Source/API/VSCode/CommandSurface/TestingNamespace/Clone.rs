//! # API::VSCode::CommandSurface::TestingNamespace::Clone: clone shares the namespace state
//!
//! ## Contract
//!
//! - clone shares the namespace state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Clone for CommandSurfaceTestingNamespace {
	fn clone(&self) -> Self {
		Self {
			store: Arc::clone(&self.store),

			transport: self.transport.clone(),
		}
	}
}

use std::sync::Arc;

use serde_json;

use super::CommandSurfaceTestingNamespace;
use crate::{
	API::VSCode::Contract::{
		Disposable::ContractDisposable as Disposable,
		ProviderStore::ContractProviderStore as ProviderStore,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
