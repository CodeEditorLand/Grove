//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Construction::New: Create a new TerminalNamespace instance (local storage only)
//!
//! ## Contract
//!
//! - Create a new TerminalNamespace instance (local storage only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WindowSurface::TerminalNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Create a new TerminalNamespace instance (local storage only).
	pub fn new() -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			terminals:Arc::new(RwLock::new(Vec::new())),

			transport:None,
		}
	}
}
