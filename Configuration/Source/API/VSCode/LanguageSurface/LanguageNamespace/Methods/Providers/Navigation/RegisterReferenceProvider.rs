//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Navigation::RegisterReferenceProvider: Register reference provider
//!
//! ## Contract
//!
//! - Register reference provider
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register reference provider
	pub fn RegisterReferenceProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("references", &selector)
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
