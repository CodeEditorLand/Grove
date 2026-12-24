//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Intelligence::RegisterCompletionItemProvider: Register completion item provider. Always returns `Ok`; `_provider` and `_trigger_characters` are ignored
//!
//! ## Contract
//!
//! - Register completion item provider. Always returns `Ok`; `_provider` and `_trigger_characters` are ignored.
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
	/// Register completion item provider.
	/// Always returns `Ok`; `_provider` and `_trigger_characters` are ignored.
	pub async fn RegisterCompletionItemProvider<T:CompletionItemProvider>(
		&self,

		selector:DocumentSelector,

		_provider:T,

		trigger_characters:Option<Vec<String>>,
	) -> Result<Disposable, String> {
		let TriggerStr =
			trigger_characters.map(|Characters| Characters.join(","));

		Ok(self.register_with_trigger(
			"completion",
			&selector,
			TriggerStr.as_deref(),
		))
	}
}
