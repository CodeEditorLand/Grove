//! # VSCode::CommandSurface::DebugNamespace::Methods::Events::OnDidReceiveDebugSessionCustomEvent: Subscribe to custom debug-session events
//!
//! ## Contract
//!
//! - Subscribe to custom debug-session events.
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
	/// Subscribe to custom debug-session events.
	pub fn OnDidReceiveDebugSessionCustomEvent(&self) -> Disposable {
		self.Subscribe("onDidReceiveDebugSessionCustomEvent")
	}
}
