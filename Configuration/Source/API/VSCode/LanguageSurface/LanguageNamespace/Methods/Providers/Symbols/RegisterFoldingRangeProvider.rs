//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Symbols::RegisterFoldingRangeProvider: Register folding range provider
//!
//! ## Contract
//!
//! - Register folding range provider
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register folding range provider
	pub fn RegisterFoldingRangeProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("foldingRange", &selector)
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
