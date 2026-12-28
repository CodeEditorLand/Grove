//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Languages::GetLanguages: Read the cached language identifiers
//!
//! ## Contract
//!
//! - Read the cached language identifiers.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Read the cached language identifiers.
	pub fn GetLanguages(&self) -> Vec<String> {
		self.languages.read().map(|Cache| Cache.clone()).unwrap_or_default()
	}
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
