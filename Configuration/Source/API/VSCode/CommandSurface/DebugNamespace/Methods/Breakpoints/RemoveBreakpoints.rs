//! # VSCode::CommandSurface::DebugNamespace::Methods::Breakpoints::RemoveBreakpoints: Remove breakpoints
//!
//! ## Contract
//!
//! - Remove breakpoints.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Remove breakpoints.
	pub fn RemoveBreakpoints(
		&self,

		Breakpoints:Vec<serde_json::Value>,
	) -> Result<(), String> {
		self.RemoveLocalBreakpoints(&Breakpoints);

		if self.transport.is_some() {
			self.Forward(
				"debug:removeBreakpoints",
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
