//! # VSCode::CommandSurface::DebugNamespace::Methods::Events::OnDidStartDebugSession: Subscribe to debug-session starts
//!
//! ## Contract
//!
//! - Subscribe to debug-session starts.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to debug-session starts.
	pub fn OnDidStartDebugSession(&self) -> Disposable {
		self.Subscribe("onDidStartDebugSession")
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
