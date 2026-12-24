//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Events::OnDidStartTask: Subscribe to task starts
//!
//! ## Contract
//!
//! - Subscribe to task starts.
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
	/// Subscribe to task starts.
	pub fn OnDidStartTask(&self) -> Disposable {
		self.Subscribe("onDidStartTask")
	}
}
