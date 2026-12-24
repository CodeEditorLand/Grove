//! # VSCode::CommandSurface::DebugNamespace::Methods::Sessions::StartDebugging: Ask Mountain to start debugging with `Config`; refuses when no transport is wired
//!
//! ## Contract
//!
//! - Ask Mountain to start debugging with `Config`; refuses when no transport is wired.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Ask Mountain to start debugging with `Config`; refuses when no
	/// transport is wired.
	///
	/// # Errors
	///
	/// Returns `Err` when no transport is wired or the request cannot be
	/// serialised.
	pub fn StartDebugging(
		&self,

		Config:serde_json::Value,
	) -> Result<(), String> {
		self.Forward("debug.startDebugging", "config", Config)
	}
}

use crate::API::VSCode::CommandSurface::DebugNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
