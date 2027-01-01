//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Diagnostics::CreateDiagnosticCollection: Register diagnostic collection
//!
//! ## Contract
//!
//! - Register diagnostic collection
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLanguageNamespace {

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
		CommandSurface::DiagnosticCollection::CommandSurfaceDiagnosticCollection as DiagnosticCollection,
		Contract::{
			Disposable::ContractDisposable as Disposable,
			DocumentFilter::ContractDocumentFilter as DocumentFilter,
			DocumentSelector::ContractDocumentSelector as DocumentSelector,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		LanguageSurface::{
			CompletionItemProvider::CompletionItemProvider::CompletionItemProviderCompletionItemProvider as CompletionItemProvider,
			LanguageNamespace::LanguageSurfaceLanguageNamespace,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
