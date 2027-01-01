//! # VSCode::CommandSurface::DebugNamespace::Methods::Events::OnDidChangeBreakpoints: Subscribe to breakpoint changes
//!
//! ## Contract
//!
//! - Subscribe to breakpoint changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Subscribe to breakpoint changes.
	pub fn OnDidChangeBreakpoints(&self) -> Disposable {
		self.Subscribe("onDidChangeBreakpoints")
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
