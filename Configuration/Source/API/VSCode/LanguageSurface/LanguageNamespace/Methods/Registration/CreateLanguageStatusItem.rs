//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Registration::CreateLanguageStatusItem: Create a language status item
//!
//! ## Contract
//!
//! - Create a language status item.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
		CommandSurface::DiagnosticCollection::Struct as DiagnosticCollection,
		Contract::{
			Disposable::Struct as Disposable,
			DocumentFilter::Struct as DocumentFilter,
			DocumentSelector::Type as DocumentSelector,
			ProviderStore::Struct as ProviderStore,
			Registration,
		},
		LanguageSurface::{
			CompletionItemProvider::CompletionItemProvider::Trait as CompletionItemProvider,
			LanguageNamespace::Struct,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
