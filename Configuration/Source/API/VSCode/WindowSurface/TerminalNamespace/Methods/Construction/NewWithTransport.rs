//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Construction::NewWithTransport: Create a new TerminalNamespace wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a new TerminalNamespace wired to a Mountain transport.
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
	/// Create a new TerminalNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			terminals:Arc::new(RwLock::new(Vec::new())),

			transport:Some(transport),
		}
	}
}
