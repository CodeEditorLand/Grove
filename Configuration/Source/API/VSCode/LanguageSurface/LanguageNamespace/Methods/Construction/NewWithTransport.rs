//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Construction::NewWithTransport: Create a new LanguageNamespace wired to a Mountain transport. Registrations are forwarded via `SendNoResponse` as JSON notifications
//!
//! ## Contract
//!
//! - Create a new LanguageNamespace wired to a Mountain transport. Registrations are forwarded via `SendNoResponse` as JSON notifications.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::LanguageSurface::LanguageNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::DocumentFilter::Struct as DocumentFilter,
		LanguageSurface::CompletionItemProvider::CompletionItemProvider::Trait as CompletionItemProvider,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
use crate::API::VSCode::{
	CommandSurface::DiagnosticCollection::Struct as DiagnosticCollection,
	Contract::{
		Disposable::Struct as Disposable,
		DocumentSelector::Type as DocumentSelector,
		ProviderStore::Struct as ProviderStore,
		Registration,
	},
};

impl Struct {
	/// Create a new LanguageNamespace wired to a Mountain transport.
	/// Registrations are forwarded via `SendNoResponse` as JSON
	/// notifications.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			languages:Arc::new(RwLock::new(Vec::new())),

			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}
}
