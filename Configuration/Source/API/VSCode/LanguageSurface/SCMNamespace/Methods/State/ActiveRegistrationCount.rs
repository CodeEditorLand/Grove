//! # API::VSCode::LanguageSurface::SCMNamespace::Methods::State::ActiveRegistrationCount: Returns the number of active source-control registrations
//!
//! ## Contract
//!
//! - Returns the number of active source-control registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::LanguageSurface::SCMNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};

impl Struct {
	/// Returns the number of active source-control registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
}
