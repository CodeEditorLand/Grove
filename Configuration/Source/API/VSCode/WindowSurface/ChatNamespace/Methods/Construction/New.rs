//! # API::VSCode::WindowSurface::ChatNamespace::Methods::Construction::New: Create a new ChatNamespace instance (local storage only)
//!
//! ## Contract
//!
//! - Create a new ChatNamespace instance (local storage only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WindowSurface::ChatNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Create a new ChatNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}
}
