//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Construction::New: Create a new LanguageNamespace instance (local storage only)
//!
//! ## Contract
//!
//! - Create a new LanguageNamespace instance (local storage only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLanguageNamespace {
	/// Create a new LanguageNamespace instance (local storage only).
	pub fn new() -> Self {
		Self {
			languages: Arc::new(RwLock::new(Vec::new())),

			store: Arc::new(ProviderStore::default()),

			transport: None,
		}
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
