//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Semantic::RegisterDocumentRangeSemanticTokensProvider: Register a document range semantic tokens provider
//!
//! ## Contract
//!
//! - Register a document range semantic tokens provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Register a document range semantic tokens provider.
	pub fn RegisterDocumentRangeSemanticTokensProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("documentRangeSemanticTokens", &selector)
	}
}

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
