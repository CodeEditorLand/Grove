//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Editing::RegisterDocumentRangeFormattingEditProvider: Register document range formatting provider
//!
//! ## Contract
//!
//! - Register document range formatting provider
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Register document range formatting provider
	pub fn RegisterDocumentRangeFormattingEditProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("documentRangeFormatting", &selector)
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
