//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Navigation::RegisterCallHierarchyProvider: Register call hierarchy provider
//!
//! ## Contract
//!
//! - Register call hierarchy provider
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

impl Struct {
	/// Register call hierarchy provider
	pub fn RegisterCallHierarchyProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("callHierarchy", &selector)
	}
}
