//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Operations::LocalTerminals: Snapshot the locally tracked terminals
//!
//! ## Contract
//!
//! - Snapshot the locally tracked terminals.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WindowSurface::TerminalNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Snapshot the locally tracked terminals.
	pub fn LocalTerminals(&self) -> Vec<serde_json::Value> {
		self.terminals
			.read()
			.map(|Terminals| Terminals.clone())
			.unwrap_or_default()
	}
}
