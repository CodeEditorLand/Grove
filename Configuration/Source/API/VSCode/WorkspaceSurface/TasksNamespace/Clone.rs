//! # API::VSCode::WorkspaceSurface::TasksNamespace::Clone: clone shares the namespace state
//!
//! ## Contract
//!
//! - clone shares the namespace state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use super::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};

impl Clone for Struct {
	fn clone(&self) -> Self {
		Self {
			executions:Arc::clone(&self.executions),

			store:Arc::clone(&self.store),

			transport:self.transport.clone(),
		}
	}
}
