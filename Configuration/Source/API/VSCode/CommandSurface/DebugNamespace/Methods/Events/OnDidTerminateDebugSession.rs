//! # VSCode::CommandSurface::DebugNamespace::Methods::Events::OnDidTerminateDebugSession: Subscribe to debug-session terminations
//!
//! ## Contract
//!
//! - Subscribe to debug-session terminations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to debug-session terminations.
	pub fn OnDidTerminateDebugSession(&self) -> Disposable {
		self.Subscribe("onDidTerminateDebugSession")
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
