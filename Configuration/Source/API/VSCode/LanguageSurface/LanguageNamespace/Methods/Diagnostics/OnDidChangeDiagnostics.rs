//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Diagnostics::OnDidChangeDiagnostics: Subscribe to diagnostics changes
//!
//! ## Contract
//!
//! - Subscribe to diagnostics changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLanguageNamespace {

	/// Subscribe to diagnostics changes.
	pub fn OnDidChangeDiagnostics(&self) -> Disposable {
		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"languageEvent",

			"onDidChangeDiagnostics",

			"",

			"languages.onDidChangeDiagnostics",

			"languages.unregisterEvent",

			"LanguageNamespace",

			"subscribed to diagnostics changes",

			"unsubscribed from diagnostics changes",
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
