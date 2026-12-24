//! # API::VSCode::WindowSurface::WebviewNamespace::Methods::Construction::NewWithTransport: Create a new WebviewNamespace wired to a Mountain transport
//!
//! ## Contract
//!
//! - Create a new WebviewNamespace wired to a Mountain transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WindowSurface::WebviewNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Create a new WebviewNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}
}
