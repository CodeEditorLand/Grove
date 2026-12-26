//! # VSCode::CommandSurface::DebugNamespace::Methods::Events::OnDidChangeActiveStackItem: Subscribe to active stack-item changes
//!
//! ## Contract
//!
//! - Subscribe to active stack-item changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to active stack-item changes.
	pub fn OnDidChangeActiveStackItem(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveStackItem")
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		CommandSurface::DebugNamespace::Struct,
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
