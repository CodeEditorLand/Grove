//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Semantic::RegisterDocumentSemanticTokensProvider: Register semantic tokens provider
//!
//! ## Contract
//!
//! - Register semantic tokens provider
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register semantic tokens provider
	pub fn RegisterDocumentSemanticTokensProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("semanticTokens", &selector)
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
