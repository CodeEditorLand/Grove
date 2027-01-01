//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Events::OnDidStartTask: Subscribe to task starts
//!
//! ## Contract
//!
//! - Subscribe to task starts.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceTasksNamespace {

	/// Subscribe to task starts.
	pub fn OnDidStartTask(&self) -> Disposable {
		self.Subscribe("onDidStartTask")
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
