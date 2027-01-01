//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Registration::CreateLanguageStatusItem: Create a language status item
//!
//! ## Contract
//!
//! - Create a language status item.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLanguageNamespace {

	/// Create a language status item.
	pub fn CreateLanguageStatusItem(
		&self,

		id:&str,

		selector:&DocumentSelector,
	) -> Disposable {
		let Languages = selector
			.iter()
			.filter_map(|Filter| Filter.language.as_deref())
			.collect::<Vec<_>>()
			.join(",");

		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"languageStatusItem",

			id,

			&Languages,

			"languages.createLanguageStatusItem",

			"languages.disposeLanguageStatusItem",

			"LanguageNamespace",

			"created language status item",

			"disposed language status item",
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
