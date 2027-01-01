//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Construction::New: Create a new TasksNamespace instance (local storage only)
//!
//! ## Contract
//!
//! - Create a new TasksNamespace instance (local storage only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceTasksNamespace {
	/// Create a new TasksNamespace instance (local storage only).
	pub fn new() -> Self {
		Self {
			executions: Arc::new(RwLock::new(Vec::new())),

			store: Arc::new(ProviderStore::default()),

			transport: None,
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
