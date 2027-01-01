//! # VSCode::CommandSurface::DebugNamespace::Methods::Events::OnDidStartDebugSession: Subscribe to debug-session starts
//!
//! ## Contract
//!
//! - Subscribe to debug-session starts.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Subscribe to debug-session starts.
	pub fn OnDidStartDebugSession(&self) -> Disposable {
		self.Subscribe("onDidStartDebugSession")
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
