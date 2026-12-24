//! # API::VSCode::WindowSurface::TerminalNamespace::Clone: clone shares the namespace state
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

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Clone for Struct {
	fn clone(&self) -> Self {
		Self {
			store:Arc::clone(&self.store),

			terminals:Arc::clone(&self.terminals),

			transport:self.transport.clone(),
		}
	}
}
