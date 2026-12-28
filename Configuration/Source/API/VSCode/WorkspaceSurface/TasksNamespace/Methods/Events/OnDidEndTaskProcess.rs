//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Events::OnDidEndTaskProcess: Subscribe to task-process ends
//!
//! ## Contract
//!
//! - Subscribe to task-process ends.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to task-process ends.
	pub fn OnDidEndTaskProcess(&self) -> Disposable {
		self.Subscribe("onDidEndTaskProcess")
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
