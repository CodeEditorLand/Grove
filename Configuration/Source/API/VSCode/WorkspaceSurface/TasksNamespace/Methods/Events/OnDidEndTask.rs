//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Events::OnDidEndTask: Subscribe to task ends
//!
//! ## Contract
//!
//! - Subscribe to task ends.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to task ends.
	pub fn OnDidEndTask(&self) -> Disposable { self.Subscribe("onDidEndTask") }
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
