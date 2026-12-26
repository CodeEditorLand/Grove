//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Languages::PrimeLanguages: Prime the cached language identifiers
//!
//! ## Contract
//!
//! - Prime the cached language identifiers.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Prime the cached language identifiers.
	pub fn PrimeLanguages(&self, languages:Vec<String>) {
		if let Ok(mut Cache) = self.languages.write() {
			*Cache = languages;
		}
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
