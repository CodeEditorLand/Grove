//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Events::OnDidEndTask: Subscribe to task ends
//!
//! ## Contract
//!
//! - Subscribe to task ends.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceTasksNamespace {

	/// Subscribe to task ends.
	pub fn OnDidEndTask(&self) -> Disposable { self.Subscribe("onDidEndTask") }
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
