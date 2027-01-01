//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Events::OnDidEndTaskProcess: Subscribe to task-process ends
//!
//! ## Contract
//!
//! - Subscribe to task-process ends.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceTasksNamespace {

	/// Subscribe to task-process ends.
	pub fn OnDidEndTaskProcess(&self) -> Disposable {
		self.Subscribe("onDidEndTaskProcess")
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
