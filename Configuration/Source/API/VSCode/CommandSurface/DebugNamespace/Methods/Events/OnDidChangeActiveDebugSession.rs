//! # VSCode::CommandSurface::DebugNamespace::Methods::Events::OnDidChangeActiveDebugSession: Subscribe to active debug-session changes
//!
//! ## Contract
//!
//! - Subscribe to active debug-session changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Subscribe to active debug-session changes.
	pub fn OnDidChangeActiveDebugSession(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveDebugSession")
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
