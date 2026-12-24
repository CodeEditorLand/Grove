//! # VSCode::CommandSurface::DebugNamespace::Methods::Events::OnDidChangeActiveDebugSession: Subscribe to active debug-session changes
//!
//! ## Contract
//!
//! - Subscribe to active debug-session changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to active debug-session changes.
	pub fn OnDidChangeActiveDebugSession(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveDebugSession")
	}
}

use crate::API::VSCode::CommandSurface::DebugNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
