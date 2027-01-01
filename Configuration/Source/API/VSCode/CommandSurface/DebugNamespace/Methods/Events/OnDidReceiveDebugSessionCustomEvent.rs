//! # VSCode::CommandSurface::DebugNamespace::Methods::Events::OnDidReceiveDebugSessionCustomEvent: Subscribe to custom debug-session events
//!
//! ## Contract
//!
//! - Subscribe to custom debug-session events.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Subscribe to custom debug-session events.
	pub fn OnDidReceiveDebugSessionCustomEvent(&self) -> Disposable {
		self.Subscribe("onDidReceiveDebugSessionCustomEvent")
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
