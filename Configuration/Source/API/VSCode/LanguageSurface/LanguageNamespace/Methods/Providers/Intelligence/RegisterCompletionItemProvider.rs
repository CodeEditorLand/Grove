//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Intelligence::RegisterCompletionItemProvider: Register completion item provider. Always returns `Ok`; `_provider` and `_trigger_characters` are ignored
//!
//! ## Contract
//!
//! - Register completion item provider. Always returns `Ok`; `_provider` and
//!   `_trigger_characters` are ignored.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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
