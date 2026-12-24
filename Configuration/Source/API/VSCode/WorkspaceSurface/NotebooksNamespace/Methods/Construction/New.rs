//! # API::VSCode::WorkspaceSurface::NotebooksNamespace::Methods::Construction::New: Create a new NotebooksNamespace instance (local storage only)
//!
//! ## Contract
//!
//! - Create a new NotebooksNamespace instance (local storage only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Create a new NotebooksNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}
}

use crate::API::VSCode::WorkspaceSurface::NotebooksNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
