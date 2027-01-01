//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Intelligence::RegisterEvaluatableExpressionProvider: Register an evaluatable expression provider
//!
//! ## Contract
//!
//! - Register an evaluatable expression provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLanguageNamespace {

	/// Register an evaluatable expression provider.
	pub fn RegisterEvaluatableExpressionProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("evaluatableExpression", &selector)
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
