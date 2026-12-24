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
