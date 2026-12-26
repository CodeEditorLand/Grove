//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Events::OnDidStartTask: Subscribe to task starts
//!
//! ## Contract
//!
//! - Subscribe to task starts.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to task starts.
	pub fn OnDidStartTask(&self) -> Disposable {
		self.Subscribe("onDidStartTask")
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
		WorkspaceSurface::TasksNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
