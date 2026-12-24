//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Registration::Register: Internal helper: insert a registration with no trigger characters and return a disposable handle. Only the selector's `language` values are forwarded to Mountain
//!
//! ## Contract
//!
//! - Internal helper: insert a registration with no trigger characters and return a disposable handle. Only the selector's `language` values are forwarded to Mountain.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Internal helper: insert a registration with no trigger characters and
	/// return a disposable handle. Only the selector's `language` values are
	/// forwarded to Mountain.
	pub(in crate::API::VSCode::LanguageSurface::LanguageNamespace) fn register(
		&self,

		provider_type:&str,

		selector:&DocumentSelector,
	) -> Disposable {
		self.register_with_trigger(provider_type, selector, None)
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
