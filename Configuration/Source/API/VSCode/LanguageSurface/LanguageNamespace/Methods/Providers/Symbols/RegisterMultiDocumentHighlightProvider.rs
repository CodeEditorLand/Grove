//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Symbols::RegisterMultiDocumentHighlightProvider: Register a multi-document highlight provider
//!
//! ## Contract
//!
//! - Register a multi-document highlight provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLanguageNamespace {
	/// Register a multi-document highlight provider.
	pub fn RegisterMultiDocumentHighlightProvider(
		&self,

		selector: DocumentSelector,
	) -> Disposable {
		self.register("multiDocumentHighlight", &selector)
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
