//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Symbols::RegisterSelectionRangeProvider: Register selection range provider
//!
//! ## Contract
//!
//! - Register selection range provider
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Register selection range provider
	pub fn RegisterSelectionRangeProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("selectionRange", &selector)
	}
}

use crate::API::VSCode::LanguageSurface::LanguageNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::DocumentFilter::Struct as DocumentFilter,
		LanguageSurface::CompletionItemProvider::CompletionItemProvider::Trait as CompletionItemProvider,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
use crate::API::VSCode::{
	CommandSurface::DiagnosticCollection::Struct as DiagnosticCollection,
	Contract::{
		Disposable::Struct as Disposable,
		DocumentSelector::Type as DocumentSelector,
		ProviderStore::Struct as ProviderStore,
		Registration,
	},
};
