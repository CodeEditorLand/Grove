//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Editing::RegisterOnTypeFormattingEditProvider: Register on-type formatting provider
//!
//! ## Contract
//!
//! - Register on-type formatting provider under a fresh handle, storing and
//!   forwarding the trigger characters; returns a `Disposable` that removes the
//!   registration and forwards its unregistration.
//!
//! ## Limits
//!
//! - The provider object itself is not transported to Mountain; only the
//!   selector filters and trigger characters are forwarded.

impl LanguageSurfaceLanguageNamespace {

	/// Register on-type formatting provider, forwarding its trigger
	/// characters.
	pub fn RegisterOnTypeFormattingEditProvider(
		&self,

		selector:DocumentSelector,

		trigger_characters:Vec<String>,
	) -> Disposable {
		self.register_with_trigger(
			"onTypeFormatting",

			&selector,

			Some(&trigger_characters),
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
