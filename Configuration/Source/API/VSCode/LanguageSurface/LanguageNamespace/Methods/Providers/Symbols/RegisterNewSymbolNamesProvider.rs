//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Symbols::RegisterNewSymbolNamesProvider: Register a new-symbol-names provider
//!
//! ## Contract
//!
//! - Register a new-symbol-names provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register a new-symbol-names provider.
	pub fn RegisterNewSymbolNamesProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("newSymbolNames", &selector)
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
