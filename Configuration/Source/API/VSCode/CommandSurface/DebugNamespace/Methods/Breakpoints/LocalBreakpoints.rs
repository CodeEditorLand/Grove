//! # VSCode::CommandSurface::DebugNamespace::Methods::Breakpoints::LocalBreakpoints: Snapshot the locally tracked breakpoints
//!
//! ## Contract
//!
//! - Snapshot the locally tracked breakpoints.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Snapshot the locally tracked breakpoints.
	pub fn LocalBreakpoints(&self) -> Vec<serde_json::Value> {
		self.breakpoints
			.read()
			.map(|Breakpoints| Breakpoints.clone())
			.unwrap_or_default()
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
