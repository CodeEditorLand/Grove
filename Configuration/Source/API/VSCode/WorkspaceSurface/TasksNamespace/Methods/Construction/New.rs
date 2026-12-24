//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Construction::New: Create a new TasksNamespace instance (local storage only)
//!
//! ## Contract
//!
//! - Create a new TasksNamespace instance (local storage only).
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
	/// Create a new TasksNamespace instance (local storage only).
	pub fn new() -> Self {
		Self {
			executions:Arc::new(RwLock::new(Vec::new())),

			store:Arc::new(ProviderStore::default()),

			transport:None,
		}
	}
}
