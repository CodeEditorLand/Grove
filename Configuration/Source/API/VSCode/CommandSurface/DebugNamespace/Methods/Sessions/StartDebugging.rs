//! # VSCode::CommandSurface::DebugNamespace::Methods::Sessions::StartDebugging: Ask Mountain to start debugging with `Config`; refuses when no transport is wired
//!
//! ## Contract
//!
//! - Ask Mountain to start debugging with `Config`; refuses when no transport
//!   is wired.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {
	/// Ask Mountain to start debugging with `Config`; refuses when no
	/// transport is wired.
	///
	/// # Errors
	///
	/// Returns `Err` when no transport is wired or the request cannot be
	/// serialised.
	pub fn StartDebugging(
		&self,

		Config: serde_json::Value,
	) -> Result<(), String> {
		self.Forward("debug.startDebugging", "config", Config)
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
