//! # VSCode::CommandSurface::DebugNamespace::Methods::Events::OnDidChangeActiveStackItem: Subscribe to active stack-item changes
//!
//! ## Contract
//!
//! - Subscribe to active stack-item changes.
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
	/// Subscribe to active stack-item changes.
	pub fn OnDidChangeActiveStackItem(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveStackItem")
	}
}
