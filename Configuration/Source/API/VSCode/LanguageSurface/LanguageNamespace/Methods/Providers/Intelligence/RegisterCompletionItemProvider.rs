//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Intelligence::RegisterCompletionItemProvider: Register completion item provider
//!
//! ## Contract
//!
//! - Register completion item provider under a fresh handle, storing and
//!   forwarding the trigger characters (as the comma-joined
//!   `trigger_characters` string and the `triggerCharacters` array); returns a
//!   `Disposable` that removes the registration and forwards its
//!   unregistration.
//!
//! ## Limits
//!
//! - The provider object itself is not transported to Mountain; only the
//!   selector's languages and trigger characters are forwarded. The method is
//!   `async` but awaits nothing.

impl LanguageSurfaceLanguageNamespace {
	/// Register completion item provider under a fresh handle, storing and
	/// forwarding its trigger characters.
	pub async fn RegisterCompletionItemProvider<T: CompletionItemProvider>(
		&self,

		selector: DocumentSelector,

		_provider: T,

		trigger_characters: Option<Vec<String>>,
	) -> Result<Disposable, String> {
		Ok(self.register_with_trigger(
			"completion",
			&selector,
			trigger_characters.as_deref(),
		))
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
