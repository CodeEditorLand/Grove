//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Editing::RegisterOnTypeFormattingEditProvider: Register on-type formatting provider
//!
//! ## Contract
//!
//! - Register on-type formatting provider under a fresh handle, storing and
//!   forwarding the trigger characters; returns a `Disposable` that removes the
//!   registration and forwards its unregistration.
//!
//! ## Limits
//!
//! - The provider object itself is not transported to Mountain; only the
//!   selector filters and trigger characters are forwarded.

impl Struct {

	/// Register on-type formatting provider, forwarding its trigger
	/// characters.
	pub fn RegisterOnTypeFormattingEditProvider(
		&self,

		selector:DocumentSelector,

		trigger_characters:Vec<String>,
	) -> Disposable {
		self.register_with_trigger(
			"onTypeFormatting",

			&selector,

			Some(&trigger_characters),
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
