//! # VSCode::CommandSurface::DebugNamespace::Methods::Breakpoints::AddBreakpoints: Add breakpoints
//!
//! ## Contract
//!
//! - Add breakpoints.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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

use crate::API::VSCode::CommandSurface::DebugNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
