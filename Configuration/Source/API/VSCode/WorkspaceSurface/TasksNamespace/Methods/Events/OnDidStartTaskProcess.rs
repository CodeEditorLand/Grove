//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Events::OnDidStartTaskProcess: Subscribe to task-process starts
//!
//! ## Contract
//!
//! - Subscribe to task-process starts.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceTasksNamespace {

	/// Subscribe to task-process starts.
	pub fn OnDidStartTaskProcess(&self) -> Disposable {
		self.Subscribe("onDidStartTaskProcess")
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
