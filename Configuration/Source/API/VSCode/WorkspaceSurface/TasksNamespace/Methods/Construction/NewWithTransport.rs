//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Construction::NewWithTransport: Create a new TasksNamespace wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a new TasksNamespace wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceTasksNamespace {
	/// Create a new TasksNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport: Arc<Transport>) -> Self {
		Self {
			executions: Arc::new(RwLock::new(Vec::new())),

			store: Arc::new(ProviderStore::default()),

			transport: Some(transport),
		}
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
		WorkspaceSurface::TasksNamespace::WorkspaceSurfaceTasksNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
