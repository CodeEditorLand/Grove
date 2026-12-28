//! # VSCode::LanguageSurface::LanguageNamespace::Methods::State::ActiveRegistrationCount: Returns the number of active provider registrations
//!
//! ## Contract
//!
//! - Returns the number of active provider registrations.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Returns the number of active provider registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		CommandSurface::DiagnosticCollection::Struct as DiagnosticCollection,
		Contract::{
			Disposable::Struct as Disposable,
			DocumentFilter::Struct as DocumentFilter,
			DocumentSelector::Type as DocumentSelector,
			ProviderStore::Struct as ProviderStore,
			Registration,
		},
		LanguageSurface::{
			CompletionItemProvider::CompletionItemProvider::Trait as CompletionItemProvider,
			LanguageNamespace::Struct,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
