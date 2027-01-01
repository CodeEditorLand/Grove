//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Languages::GlobMatch: Match a `*`/`?` glob pattern against a path
//!
//! ## Contract
//!
//! - Match a `*`/`?` glob pattern against a path through `Hosted::Glob::Match`,
//!   the one shared wildcard matcher.
//!
//! ## Limits
//!
//! - Grove owns only this VS Code method signature; the matching algorithm and
//!   its edge-case contract live in `Hosted::Glob::Match`.

impl LanguageSurfaceLanguageNamespace {
	/// Match a `*`/`?` glob pattern against a path.
	pub(in crate::API::VSCode::LanguageSurface::LanguageNamespace) fn GlobMatch(
		pattern: &str,

		path: &str,
	) -> bool {
		Hosted::Glob::Match::Fn(pattern, path)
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
