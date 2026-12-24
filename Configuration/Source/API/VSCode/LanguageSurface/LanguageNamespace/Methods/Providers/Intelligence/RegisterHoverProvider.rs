//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Intelligence::RegisterHoverProvider: Register hover provider
//!
//! ## Contract
//!
//! - Register hover provider
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Register hover provider
	pub fn RegisterHoverProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("hover", &selector)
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
