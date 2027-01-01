//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Operations::LocalTaskExecutions: Snapshot the locally tracked task executions
//!
//! ## Contract
//!
//! - Snapshot the locally tracked task executions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceTasksNamespace {

	/// Snapshot the locally tracked task executions.
	pub fn LocalTaskExecutions(&self) -> Vec<serde_json::Value> {
		self.executions
			.read()
			.map(|Executions| Executions.clone())
			.unwrap_or_default()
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
