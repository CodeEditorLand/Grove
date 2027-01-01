//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Registration::SetLanguageConfiguration: Set language configuration
//!
//! ## Contract
//!
//! - Set language configuration
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLanguageNamespace {
	/// Set language configuration
	pub fn SetLanguageConfiguration(&self, language: String) -> Disposable {
		self.register(
			"languageConfiguration",
			&vec![DocumentFilter {
				language: Some(language),
				scheme: None,
				pattern: None,
			}],
		)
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
