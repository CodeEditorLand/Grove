//! # VSCode::LanguageSurface::LanguageNamespace: the `vscode.languages` surface
//!
//! ## Contract
//!
//! - `Methods::Construction::New::new() -> Self` /
//!   `Methods::Construction::NewWithTransport::NewWithTransport(<Transport>) ->
//!   Self`: build a namespace with a private `ProviderStore`, optionally
//!   forwarding registrations to Mountain.
//! - `Methods::Providers::<Category>::Register*Provider(<Selector>, ...) ->
//!   Disposable` and
//!   `Methods::Providers::Intelligence::RegisterCompletionItemProvider(...) ->
//!   Result<Disposable, String>`: insert a registration under a fresh handle
//!   and return a `Disposable` that removes it.
//! - The full provider family from the VS Code surface is present, grouped
//!   under `Methods::Providers::{Editing, Intelligence, Navigation,
//!   Refactoring, Semantic, Symbols}`, including
//!   `RegisterDocumentLinkProvider`, `RegisterColorProvider`,
//!   `RegisterDocumentDropEditProvider`, `RegisterDocumentPasteEditProvider`,
//!   `RegisterDocumentRangeSemanticTokensProvider`,
//!   `RegisterEvaluatableExpressionProvider`, `RegisterInlineValuesProvider`,
//!   `RegisterInlineCompletionItemProvider`,
//!   `RegisterMultiDocumentHighlightProvider`, `RegisterNewSymbolNamesProvider`
//!   and `RegisterStructuralDiffProvider`.
//! - `Methods::Registration::SetLanguageConfiguration(<Language>) ->
//!   Disposable`: registers a `languageConfiguration` provider filtered to
//!   `<Language>`.
//! - `Methods::Languages::SetTextDocumentLanguage(<URI>, <Language>) ->
//!   Result<(), String>`: forwards `languages:setTextDocumentLanguage` and
//!   refuses when no transport is wired.
//! - `Methods::Languages::{GetLanguages, GetLanguagesAsync} -> Vec<String>` /
//!   `PrimeLanguages`: read the language cache / fetch
//!   `languages:getLanguages`.
//! - `Methods::Languages::Match(<Selector>, <URI>, <Language>) -> u32`: scores
//!   a selector against a language id and URI (0 = no match, 10 = language, 5 =
//!   scheme, 1 = pattern).
//! - `Methods::Registration::CreateLanguageStatusItem(<ID>, <Selector>) ->
//!   Disposable` and `Methods::Diagnostics::OnDidChangeDiagnostics() ->
//!   Disposable`: register and forward lifecycle notifications.
//! - `Methods::Diagnostics::CreateDiagnosticCollection(<Name>) ->
//!   DiagnosticCollection`: returns a collection wired to the namespace's
//!   transport when present.
//! - `Methods::State::ActiveRegistrationCount() -> usize`: returns the number
//!   of stored registrations.
//! - `MUST` forward a registration to Mountain as a `SendNoResponse`
//!   notification only when a transport is wired.
//! - `MUST NOT` wait for a Mountain reply; notification sends are spawned as
//!   background tasks.
//!
//! ## Limits
//!
//! - Does not send the provider object to Mountain; the serialized document
//!   selector (with the comma-joined language ids kept as `languages`) and the
//!   trigger characters as both a `triggerCharacters` array and the
//!   comma-joined `trigger_characters` string are forwarded.
//! - Provider registrations use Mountain's snake-case `register_*_provider` /
//!   `unregister_*_provider` wire names; provider types without a mapped wire
//!   keep the legacy `register_<ProviderType>` spelling.
//! - `RegisterCompletionItemProvider` and
//!   `RegisterOnTypeFormattingEditProvider` store and forward their trigger
//!   characters; the provider object itself is still dropped, and
//!   `RegisterCompletionItemProvider` is `async` but awaits nothing.
//! - On disposal the Mountain-side provider is unregistered with a spawned
//!   `unregister_*_provider` (or legacy `unregister_<ProviderType>`)
//!   notification when a transport is wired; serialization failures for
//!   forwarded notifications are discarded.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Methods`: `Construction`, `Diagnostics`, `Languages`, `Providers`
//!   (`Editing`, `Intelligence`, `Navigation`, `Refactoring`, `Semantic`,
//!   `Symbols`), `Registration`, `State`.
//! - `Clone`: the `Clone` impl.
//! - `Test`: the language tests.

pub mod Clone;

pub mod Methods;

#[cfg(test)]
mod Test;

/// Languages namespace - mirrors the full vscode.languages API surface.
///
/// Each `register_*_provider` method:
/// 1. Assigns a unique handle from the atomic counter
/// 2. Stores the registration in `ProviderStore` for lifecycle tracking
/// 3. If a Mountain `Transport` is wired, forwards a `SendNoResponse` JSON
///    notification with `method` and `parameters` so that Mountain can store
///    the provider in its `ProviderRegistry`
/// 4. Returns a `Disposable` that removes the registration on dispose
#[derive(Debug)]
pub struct LanguageSurfaceLanguageNamespace {

	/// Active provider registration store.
	pub(in crate::API::VSCode::LanguageSurface::LanguageNamespace) store:
		Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding registrations.
	pub(in crate::API::VSCode::LanguageSurface::LanguageNamespace) transport:
		Option<Arc<Transport>>,

	/// Cached language identifiers for the synchronous accessor.
	pub(in crate::API::VSCode::LanguageSurface::LanguageNamespace) languages:
		Arc<RwLock<Vec<String>>>,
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
		LanguageSurface::CompletionItemProvider::CompletionItemProvider::CompletionItemProviderCompletionItemProvider as CompletionItemProvider,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
