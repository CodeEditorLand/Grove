//! # VSCode::CommandSurface::DebugNamespace::Methods::Sessions::StopDebugging: Ask Mountain to stop debugging; refuses when no transport is wired
//!
//! ## Contract
//!
//! - Ask Mountain to stop debugging; refuses when no transport is wired.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Ask Mountain to stop debugging; refuses when no transport is wired.
	///
	/// # Errors
	///
	/// Returns `Err` when no transport is wired.
	pub fn StopDebugging(&self) -> Result<(), String> {
		self.Forward("debug.stopDebugging", "config", serde_json::Value::Null)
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
