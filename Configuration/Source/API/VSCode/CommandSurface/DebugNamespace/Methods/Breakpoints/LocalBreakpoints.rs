//! # VSCode::CommandSurface::DebugNamespace::Methods::Breakpoints::LocalBreakpoints: Snapshot the locally tracked breakpoints
//!
//! ## Contract
//!
//! - Snapshot the locally tracked breakpoints.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::CommandSurface::DebugNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};

impl Struct {
	/// Snapshot the locally tracked breakpoints.
	pub fn LocalBreakpoints(&self) -> Vec<serde_json::Value> {
		self.breakpoints
			.read()
			.map(|Breakpoints| Breakpoints.clone())
			.unwrap_or_default()
	}
}
