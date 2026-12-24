//! # VSCode::CommandSurface::DebugNamespace::Methods::Sessions::StopDebugging: Ask Mountain to stop debugging; refuses when no transport is wired
//!
//! ## Contract
//!
//! - Ask Mountain to stop debugging; refuses when no transport is wired.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Ask Mountain to stop debugging; refuses when no transport is wired.
	///
	/// # Errors
	///
	/// Returns `Err` when no transport is wired.
	pub fn StopDebugging(&self) -> Result<(), String> {
		self.Forward("debug.stopDebugging", "config", serde_json::Value::Null)
	}
}

use crate::API::VSCode::CommandSurface::DebugNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
