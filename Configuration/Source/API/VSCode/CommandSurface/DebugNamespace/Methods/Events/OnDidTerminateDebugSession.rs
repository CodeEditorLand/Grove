//! # VSCode::CommandSurface::DebugNamespace::Methods::Events::OnDidTerminateDebugSession: Subscribe to debug-session terminations
//!
//! ## Contract
//!
//! - Subscribe to debug-session terminations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Subscribe to debug-session terminations.
	pub fn OnDidTerminateDebugSession(&self) -> Disposable {
		self.Subscribe("onDidTerminateDebugSession")
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		CommandSurface::DebugNamespace::CommandSurfaceDebugNamespace,
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
