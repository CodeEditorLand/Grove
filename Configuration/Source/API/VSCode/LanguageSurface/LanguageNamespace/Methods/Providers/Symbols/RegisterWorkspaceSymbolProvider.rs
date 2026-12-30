//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Symbols::RegisterWorkspaceSymbolProvider: Register workspace symbol provider
//!
//! ## Contract
//!
//! - Register workspace symbol provider
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register workspace symbol provider
	pub fn RegisterWorkspaceSymbolProvider(&self) -> Disposable {
		self.register("workspaceSymbol", &Vec::new())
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
