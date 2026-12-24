//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Events::OnDidEndTaskProcess: Subscribe to task-process ends
//!
//! ## Contract
//!
//! - Subscribe to task-process ends.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WorkspaceSurface::TasksNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};

impl Struct {
	/// Subscribe to task-process ends.
	pub fn OnDidEndTaskProcess(&self) -> Disposable {
		self.Subscribe("onDidEndTaskProcess")
	}
}
