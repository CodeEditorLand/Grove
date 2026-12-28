//! # VSCode::CommandSurface::DebugNamespace::Methods::Events::OnDidReceiveDebugSessionCustomEvent: Subscribe to custom debug-session events
//!
//! ## Contract
//!
//! - Subscribe to custom debug-session events.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to custom debug-session events.
	pub fn OnDidReceiveDebugSessionCustomEvent(&self) -> Disposable {
		self.Subscribe("onDidReceiveDebugSessionCustomEvent")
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
