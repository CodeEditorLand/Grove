//! # API::VSCode::ExtensionSurface::AuthenticationNamespace::Methods::State::ActiveRegistrationCount: Returns the number of active authentication-provider registrations
//!
//! ## Contract
//!
//! - Returns the number of active authentication-provider registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::ExtensionSurface::AuthenticationNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Returns the number of active authentication-provider registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
}
