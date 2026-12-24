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

use crate::API::VSCode::CommandSurface::DebugNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
