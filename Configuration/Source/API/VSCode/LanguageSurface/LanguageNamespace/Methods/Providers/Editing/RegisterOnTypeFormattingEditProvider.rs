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
