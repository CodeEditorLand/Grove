//! # VSCode::CommandSurface::DebugNamespace::Methods::Events::OnDidChangeBreakpoints: Subscribe to breakpoint changes
//!
//! ## Contract
//!
//! - Subscribe to breakpoint changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to breakpoint changes.
	pub fn OnDidChangeBreakpoints(&self) -> Disposable {
		self.Subscribe("onDidChangeBreakpoints")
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
