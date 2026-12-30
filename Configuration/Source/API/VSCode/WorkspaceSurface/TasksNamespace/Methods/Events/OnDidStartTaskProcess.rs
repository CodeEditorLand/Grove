//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Events::OnDidStartTaskProcess: Subscribe to task-process starts
//!
//! ## Contract
//!
//! - Subscribe to task-process starts.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to task-process starts.
	pub fn OnDidStartTaskProcess(&self) -> Disposable {
		self.Subscribe("onDidStartTaskProcess")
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
