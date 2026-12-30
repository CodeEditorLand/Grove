//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Diagnostics::CreateDiagnosticCollection: Register diagnostic collection
//!
//! ## Contract
//!
//! - Register diagnostic collection
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register diagnostic collection
	pub fn CreateDiagnosticCollection(
		&self,

		name:Option<String>,
	) -> DiagnosticCollection {
		match &self.transport {
			Some(t) => {
				DiagnosticCollection::NewWithTransport(name, Arc::clone(t))
			},

			None => DiagnosticCollection::new(name),
		}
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
