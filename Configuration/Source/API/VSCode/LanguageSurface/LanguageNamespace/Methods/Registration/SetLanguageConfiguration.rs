//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Registration::SetLanguageConfiguration: Set language configuration
//!
//! ## Contract
//!
//! - Set language configuration
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Set language configuration
	pub fn SetLanguageConfiguration(&self, language:String) -> Disposable {
		self.register(
			"languageConfiguration",

			&vec![DocumentFilter {
				language:Some(language),
				scheme:None,
				pattern:None,
			}],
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
