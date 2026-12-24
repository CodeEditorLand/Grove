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

use crate::API::VSCode::WorkspaceSurface::TasksNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
