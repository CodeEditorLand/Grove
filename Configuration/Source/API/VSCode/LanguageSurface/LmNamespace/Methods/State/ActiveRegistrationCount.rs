//! # API::VSCode::LanguageSurface::LmNamespace::Methods::State::ActiveRegistrationCount: Returns the number of active language-model provider registrations
//!
//! ## Contract
//!
//! - Returns the number of active language-model provider registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Returns the number of active language-model provider registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
}

use crate::API::VSCode::LanguageSurface::LmNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
