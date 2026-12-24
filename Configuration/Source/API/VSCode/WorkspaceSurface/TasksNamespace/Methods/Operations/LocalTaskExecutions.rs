//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Operations::LocalTaskExecutions: Snapshot the locally tracked task executions
//!
//! ## Contract
//!
//! - Snapshot the locally tracked task executions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Snapshot the locally tracked task executions.
	pub fn LocalTaskExecutions(&self) -> Vec<serde_json::Value> {
		self.executions
			.read()
			.map(|Executions| Executions.clone())
			.unwrap_or_default()
	}
}

use crate::API::VSCode::WorkspaceSurface::TasksNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
