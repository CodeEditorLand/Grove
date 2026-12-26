//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Editing::RegisterOnTypeFormattingEditProvider: Register on-type formatting provider
//!
//! ## Contract
//!
//! - Register on-type formatting provider
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register on-type formatting provider
	pub fn RegisterOnTypeFormattingEditProvider(
		&self,

		selector:DocumentSelector,

		_trigger_characters:Vec<String>,
	) -> Disposable {
		self.register("onTypeFormatting", &selector)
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
