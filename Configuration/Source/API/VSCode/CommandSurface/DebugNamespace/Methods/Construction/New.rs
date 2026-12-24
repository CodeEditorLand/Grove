//! # VSCode::CommandSurface::DebugNamespace::Methods::Construction::New: Create a new DebugNamespace instance (local storage only)
//!
//! ## Contract
//!
//! - Create a new DebugNamespace instance (local storage only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Create a new DebugNamespace instance (local storage only).
	pub fn new() -> Self {
		Self {
			breakpoints:Arc::new(RwLock::new(Vec::new())),

			store:Arc::new(ProviderStore::default()),

			transport:None,
		}
	}
}

use crate::API::VSCode::CommandSurface::DebugNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
