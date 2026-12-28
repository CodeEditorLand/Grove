//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Symbols::RegisterStructuralDiffProvider: Register a structural diff provider
//!
//! ## Contract
//!
//! - Register a structural diff provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register a structural diff provider.
	pub fn RegisterStructuralDiffProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("structuralDiff", &selector)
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
