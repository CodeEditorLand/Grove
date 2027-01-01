//! # API::VSCode::WorkspaceSurface::TasksNamespace::Clone: clone shares the namespace state
//!
//! ## Contract
//!
//! - clone shares the namespace state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Clone for WorkspaceSurfaceTasksNamespace {
	fn clone(&self) -> Self {
		Self {
			executions: Arc::clone(&self.executions),

			store: Arc::clone(&self.store),

			transport: self.transport.clone(),
		}
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use super::WorkspaceSurfaceTasksNamespace;
use crate::{
	API::VSCode::Contract::{
		Disposable::ContractDisposable as Disposable,
		ProviderStore::ContractProviderStore as ProviderStore,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
