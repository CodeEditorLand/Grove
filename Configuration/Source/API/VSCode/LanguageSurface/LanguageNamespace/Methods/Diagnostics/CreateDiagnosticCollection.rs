//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Diagnostics::CreateDiagnosticCollection: Register diagnostic collection
//!
//! ## Contract
//!
//! - Register diagnostic collection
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
