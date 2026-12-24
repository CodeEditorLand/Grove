//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::State::ActiveRegistrationCount: Returns the number of active task provider registrations
//!
//! ## Contract
//!
//! - Returns the number of active task provider registrations.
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
	/// Returns the number of active task provider registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
}
