//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Diagnostics::OnDidChangeDiagnostics: Subscribe to diagnostics changes
//!
//! ## Contract
//!
//! - Subscribe to diagnostics changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Subscribe to diagnostics changes.
	pub fn OnDidChangeDiagnostics(&self) -> Disposable {
		Registration::Register::Fn(
			&self.store,

			&self.transport,

			"languageEvent",

			"onDidChangeDiagnostics",

			"",

			"languages.onDidChangeDiagnostics",

			"languages.unregisterEvent",

			"LanguageNamespace",

			"subscribed to diagnostics changes",

			"unsubscribed from diagnostics changes",
		)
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
