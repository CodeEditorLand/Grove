//! # VSCode::CommandSurface::DebugNamespace::Methods::Breakpoints::AddBreakpoints: Add breakpoints
//!
//! ## Contract
//!
//! - Add breakpoints.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Add breakpoints.
	pub fn AddBreakpoints(
		&self,

		Breakpoints:Vec<serde_json::Value>,
	) -> Result<(), String> {
		self.StoreBreakpoints(&Breakpoints);

		if self.transport.is_some() {
			self.Forward(
				"debug:addBreakpoints",

				"breakpoints",

				serde_json::json!(Breakpoints),
			)?;
		}

		Ok(())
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
