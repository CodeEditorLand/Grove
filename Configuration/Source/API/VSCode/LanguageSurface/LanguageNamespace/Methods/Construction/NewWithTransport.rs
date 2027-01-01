//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Construction::NewWithTransport: Create a new LanguageNamespace wired to a Mountain transport. Registrations are forwarded via `SendNoResponse` as JSON notifications
//!
//! ## Contract
//!
//! - Create a new LanguageNamespace wired to a Mountain transport.
//!   Registrations are forwarded via `SendNoResponse` as JSON notifications.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLanguageNamespace {
	/// Create a new LanguageNamespace wired to a Mountain transport.
	/// Registrations are forwarded via `SendNoResponse` as JSON
	/// notifications.
	pub fn NewWithTransport(transport: Arc<Transport>) -> Self {
		Self {
			languages: Arc::new(RwLock::new(Vec::new())),

			store: Arc::new(ProviderStore::default()),

			transport: Some(transport),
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
