//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Registration::Register: Internal helper: insert a registration with no trigger characters and return a disposable handle. Only the selector's `language` values are forwarded to Mountain
//!
//! ## Contract
//!
//! - Internal helper: insert a registration with no trigger characters and
//!   return a disposable handle. Only the selector's `language` values are
//!   forwarded to Mountain.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLanguageNamespace {
	/// Internal helper: insert a registration with no trigger characters and
	/// return a disposable handle. Only the selector's `language` values are
	/// forwarded to Mountain.
	pub(in crate::API::VSCode::LanguageSurface::LanguageNamespace) fn register(
		&self,

		provider_type: &str,

		selector: &DocumentSelector,
	) -> Disposable {
		self.register_with_trigger(provider_type, selector, None)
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
