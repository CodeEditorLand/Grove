//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Symbols::RegisterMultiDocumentHighlightProvider: Register a multi-document highlight provider
//!
//! ## Contract
//!
//! - Register a multi-document highlight provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register a multi-document highlight provider.
	pub fn RegisterMultiDocumentHighlightProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("multiDocumentHighlight", &selector)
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
