//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Construction::New: Create a new LanguageNamespace instance (local storage only)
//!
//! ## Contract
//!
//! - Create a new LanguageNamespace instance (local storage only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Create a new LanguageNamespace instance (local storage only).
	pub fn new() -> Self {
		Self {
			languages:Arc::new(RwLock::new(Vec::new())),

			store:Arc::new(ProviderStore::default()),

			transport:None,
		}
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
