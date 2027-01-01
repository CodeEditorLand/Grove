//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Semantic::RegisterDocumentSemanticTokensProvider: Register semantic tokens provider
//!
//! ## Contract
//!
//! - Register semantic tokens provider
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLanguageNamespace {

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
		CommandSurface::DiagnosticCollection::CommandSurfaceDiagnosticCollection as DiagnosticCollection,
		Contract::{
			Disposable::ContractDisposable as Disposable,
			DocumentFilter::ContractDocumentFilter as DocumentFilter,
			DocumentSelector::ContractDocumentSelector as DocumentSelector,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		LanguageSurface::{
			CompletionItemProvider::CompletionItemProvider::CompletionItemProviderCompletionItemProvider as CompletionItemProvider,
			LanguageNamespace::LanguageSurfaceLanguageNamespace,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
