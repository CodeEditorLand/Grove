//! # VSCode::LanguageNamespace: the `vscode.languages` surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build a
//!   namespace with a private `ProviderStore`, optionally forwarding
//!   registrations to Mountain.
//! - `Register*Provider(<Selector>, ...) -> Disposable` and
//!   `RegisterCompletionItemProvider(...) -> Result<Disposable, String>`:
//!   insert a registration under a fresh handle and return a `Disposable` that
//!   removes it.
//! - The full provider family from the VS Code surface is present, including
//!   `RegisterDocumentLinkProvider`, `RegisterColorProvider`,
//!   `RegisterDocumentDropEditProvider`, `RegisterDocumentPasteEditProvider`,
//!   `RegisterDocumentRangeSemanticTokensProvider`,
//!   `RegisterEvaluatableExpressionProvider`, `RegisterInlineValuesProvider`,
//!   `RegisterInlineCompletionItemProvider`,
//!   `RegisterMultiDocumentHighlightProvider`, `RegisterNewSymbolNamesProvider`
//!   and `RegisterStructuralDiffProvider`.
//! - `SetLanguageConfiguration(<Language>) -> Disposable`: registers a
//!   `languageConfiguration` provider filtered to `<Language>`.
//! - `SetTextDocumentLanguage(<Uri>, <Language>) -> Result<(), String>`:
//!   forwards `languages:setTextDocumentLanguage` and refuses when no transport
//!   is wired.
//! - `GetLanguages() -> Vec<String>` / `GetLanguagesAsync() -> Vec<String>`:
//!   read the language cache / fetch `languages:getLanguages`.
//! - `Match(<Selector>, <Uri>, <Language>) -> u32`: scores a selector against a
//!   language id and URI (0 = no match, 10 = language, 5 = scheme, 1 =
//!   pattern).
//! - `CreateLanguageStatusItem(<ID>, <Selector>) -> Disposable` and
//!   `OnDidChangeDiagnostics() -> Disposable`: register and forward lifecycle
//!   notifications.
//! - `CreateDiagnosticCollection(<Name>) -> DiagnosticCollection`: returns a
//!   collection wired to the namespace's transport when present.
//! - `ActiveRegistrationCount() -> usize`: returns the number of stored
//!   registrations.
//! - `MUST` forward a registration to Mountain as a `SendNoResponse`
//!   notification only when a transport is wired.
//! - `MUST NOT` wait for a Mountain reply; notification sends are spawned as
//!   background tasks.
//!
//! ## Limits
//!
//! - Does not send the provider object to Mountain; the comma-joined `language`
//!   values of the selector and the comma-joined trigger characters are
//!   forwarded.
//! - `RegisterCompletionItemProvider` stores and forwards its trigger
//!   characters; the provider object itself is still dropped, and it is `async`
//!   but awaits nothing.
//! - On disposal the Mountain-side provider is unregistered with a spawned
//!   `unregister_<provider>` notification when a transport is wired;
//!   serialization failures for forwarded notifications are discarded.

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		CompletionItemProvider::CompletionItemProvider::Trait as CompletionItemProvider,
		DocumentFilter::Struct as DocumentFilter,
	},
	Transport::Strategy::Transport,
	dev_log,
};
use super::{
	DiagnosticCollection::DiagnosticCollection,
	Disposable::Disposable,
	DocumentSelector::Type as DocumentSelector,
	ProviderStore::ProviderStore,
	Registration,
};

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
pub struct LanguageNamespace {
	/// Active provider registration store.
	store:Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding registrations.
	transport:Option<Arc<Transport>>,

	/// Cached language identifiers for the synchronous accessor.
	languages:Arc<RwLock<Vec<String>>>,
}

impl Clone for LanguageNamespace {
	fn clone(&self) -> Self {
		Self {
			languages:Arc::clone(&self.languages),

			store:Arc::clone(&self.store),

			transport:self.transport.clone(),
		}
	}
}

impl LanguageNamespace {
	/// Create a new LanguageNamespace instance (local storage only).
	pub fn new() -> Self {
		Self {
			languages:Arc::new(RwLock::new(Vec::new())),

			store:Arc::new(ProviderStore::default()),

			transport:None,
		}
	}

	/// Create a new LanguageNamespace wired to a Mountain transport.
	/// Registrations are forwarded via `SendNoResponse` as JSON
	/// notifications.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			languages:Arc::new(RwLock::new(Vec::new())),

			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}

	/// Returns the number of active provider registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Internal helper: insert a registration with no trigger characters and
	/// return a disposable handle. Only the selector's `language` values are
	/// forwarded to Mountain.
	fn register(
		&self,

		provider_type:&str,

		selector:&DocumentSelector,
	) -> Disposable {
		self.register_with_trigger(provider_type, selector, None)
	}

	/// Internal helper: insert a registration (optionally with trigger
	/// characters) and return a disposable handle.
	fn register_with_trigger(
		&self,

		provider_type:&str,

		selector:&DocumentSelector,

		trigger_characters:Option<&str>,
	) -> Disposable {
		let ProviderTypeOwned = provider_type.to_string();

		let SelectorStr = selector
			.iter()
			.filter_map(|F| F.language.as_deref())
			.collect::<Vec<_>>()
			.join(",");

		let TriggerStr = trigger_characters.unwrap_or("").to_string();

		let Handle = self.store.insert_with_trigger(
			&ProviderTypeOwned,
			&SelectorStr,
			&TriggerStr,
		);

		let Store = Arc::clone(&self.store);

		dev_log!(
			"extensions",
			"[LanguageNamespace] registered {} handle={} selector={} triggers={}",
			ProviderTypeOwned,
			Handle,
			SelectorStr,
			TriggerStr
		);

		// Forward registration to Mountain if transport is wired
		match &self.transport {
			Some(Transport) => {
				let Notification = serde_json::json!({
					"method": format!("register_{}", ProviderTypeOwned),
					"parameters": {
						"extension_id": "grove-extension",
						"handle": Handle,
						"language_selector": SelectorStr,
						"trigger_characters": TriggerStr,
					}
				});

				match serde_json::to_vec(&Notification) {
					Ok(Bytes) => {
						let TransportClone = Arc::clone(Transport);

						tokio::spawn(async move {
							let _ = TransportClone.SendNoResponse(&Bytes).await;
						});
					},

					Err(_) => {},
				}
			},

			None => {},
		}

		let TransportForDispose = self.transport.as_ref().map(Arc::clone);

		let DisposableType = ProviderTypeOwned.clone();

		Disposable::WithCallback(Box::new(move || {
			Store.remove(Handle);

			dev_log!(
				"extensions",
				"[LanguageNamespace] disposed {} handle={}",
				DisposableType,
				Handle
			);

			if let Some(Transport) = &TransportForDispose {
				let Notification = serde_json::json!({
					"method": format!("unregister_{}", DisposableType),
					"parameters": {
						"extension_id": "grove-extension",
						"handle": Handle,
					}
				});

				if let Ok(Bytes) = serde_json::to_vec(&Notification) {
					let TransportClone = Arc::clone(Transport);

					if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
						Runtime.spawn(async move {
							let _ = TransportClone.SendNoResponse(&Bytes).await;
						});
					}
				}
			}
		}))
	}

	/// Register completion item provider.
	/// Always returns `Ok`; `_provider` and `_trigger_characters` are ignored.
	pub async fn RegisterCompletionItemProvider<T:CompletionItemProvider>(
		&self,

		selector:DocumentSelector,

		_provider:T,

		trigger_characters:Option<Vec<String>>,
	) -> Result<Disposable, String> {
		let TriggerStr =
			trigger_characters.map(|Characters| Characters.join(","));

		Ok(self.register_with_trigger(
			"completion",
			&selector,
			TriggerStr.as_deref(),
		))
	}

	/// Register a document link provider.
	pub fn RegisterDocumentLinkProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("documentLink", &selector)
	}

	/// Register a color provider.
	pub fn RegisterColorProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("color", &selector)
	}

	/// Register a document drop edit provider.
	pub fn RegisterDocumentDropEditProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("documentDropEdit", &selector)
	}

	/// Register a document paste edit provider.
	pub fn RegisterDocumentPasteEditProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("documentPasteEdit", &selector)
	}

	/// Register a document range semantic tokens provider.
	pub fn RegisterDocumentRangeSemanticTokensProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("documentRangeSemanticTokens", &selector)
	}

	/// Register an evaluatable expression provider.
	pub fn RegisterEvaluatableExpressionProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("evaluatableExpression", &selector)
	}

	/// Register an inline values provider.
	pub fn RegisterInlineValuesProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("inlineValues", &selector)
	}

	/// Register an inline completion item provider.
	pub fn RegisterInlineCompletionItemProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("inlineCompletionItem", &selector)
	}

	/// Register a multi-document highlight provider.
	pub fn RegisterMultiDocumentHighlightProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("multiDocumentHighlight", &selector)
	}

	/// Register a new-symbol-names provider.
	pub fn RegisterNewSymbolNamesProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("newSymbolNames", &selector)
	}

	/// Register a structural diff provider.
	pub fn RegisterStructuralDiffProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("structuralDiff", &selector)
	}

	/// Set the language of a text document.
	pub fn SetTextDocumentLanguage(
		&self,

		uri:&str,

		language:&str,
	) -> Result<(), String> {
		let Some(Transport) = &self.transport else {
			return Err(
				"languages:setTextDocumentLanguage requires a transport"
					.to_string(),
			);
		};

		let Notification = serde_json::json!({
			"method": "languages:setTextDocumentLanguage",
			"parameters": { "language": language, "uri": uri },
		});

		let Bytes = serde_json::to_vec(&Notification).map_err(|e| {
			format!("languages:setTextDocumentLanguage serialise: {}", e)
		})?;

		let TransportClone = Arc::clone(Transport);

		if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
			Runtime.spawn(async move {
				let _ = TransportClone.SendNoResponse(&Bytes).await;
			});
		}

		Ok(())
	}

	/// Prime the cached language identifiers.
	pub fn PrimeLanguages(&self, languages:Vec<String>) {
		if let Ok(mut Cache) = self.languages.write() {
			*Cache = languages;
		}
	}

	/// Read the cached language identifiers.
	pub fn GetLanguages(&self) -> Vec<String> {
		self.languages.read().map(|Cache| Cache.clone()).unwrap_or_default()
	}

	/// Fetch the language identifiers from Mountain and cache them.
	pub async fn GetLanguagesAsync(&self) -> Vec<String> {
		let Some(Transport) = &self.transport else {
			return self.GetLanguages();
		};

		let msg = serde_json::json!({
			"method": "languages:getLanguages",
			"parameters": {},
		});

		let Ok(bytes) = serde_json::to_vec(&msg) else {
			return self.GetLanguages();
		};

		match Transport.send(&bytes).await {
			Ok(response) => {
				match serde_json::from_slice::<Vec<String>>(&response) {
					Ok(Languages) => {
						self.PrimeLanguages(Languages.clone());

						Languages
					},

					Err(e) => {
						dev_log!(
							"extensions",
							"[GetLanguagesAsync] parse error: {}",
							e
						);

						self.GetLanguages()
					},
				}
			},

			Err(e) => {
				dev_log!("extensions", "[GetLanguagesAsync] error: {}", e);

				self.GetLanguages()
			},
		}
	}

	/// Score `selector` against `uri` and `language`; 0 means no match.
	pub fn Match(
		&self,

		selector:&DocumentSelector,

		uri:&str,

		language:&str,
	) -> u32 {
		let Scheme = uri.split(':').next().unwrap_or("");

		let mut Best = 0u32;

		for Filter in selector {
			let LanguageMatch = match &Filter.language {
				Some(Expected) => Expected.as_str() == language,

				None => true,
			};

			if !LanguageMatch {
				continue;
			}

			let SchemeMatch = match &Filter.scheme {
				Some(Expected) => Expected.as_str() == Scheme,

				None => true,
			};

			if !SchemeMatch {
				continue;
			}

			let PatternMatch = match &Filter.pattern {
				Some(Pattern) => Self::GlobMatch(Pattern, uri),

				None => true,
			};

			if !PatternMatch {
				continue;
			}

			let Score = if Filter.language.is_some() {
				10
			} else if Filter.scheme.is_some() {
				5
			} else if Filter.pattern.is_some() {
				1
			} else {
				10
			};

			if Score > Best {
				Best = Score;
			}
		}

		Best
	}

	/// Match a `*`/`?` glob pattern against a path.
	fn GlobMatch(pattern:&str, path:&str) -> bool {
		let Pattern:Vec<char> = pattern.chars().collect();

		let Path:Vec<char> = path.chars().collect();

		let mut P = 0usize;

		let mut T = 0usize;

		let mut Star:Option<usize> = None;

		let mut Match = 0usize;

		while T < Path.len() {
			if P < Pattern.len() && (Pattern[P] == '?' || Pattern[P] == Path[T])
			{
				P += 1;

				T += 1;
			} else if P < Pattern.len() && Pattern[P] == '*' {
				Star = Some(P);

				Match = T;

				P += 1;
			} else if let Some(StarIndex) = Star {
				P = StarIndex + 1;

				Match += 1;

				T = Match;
			} else {
				return false;
			}
		}

		while P < Pattern.len() && Pattern[P] == '*' {
			P += 1;
		}

		P == Pattern.len()
	}

	/// Create a language status item.
	pub fn CreateLanguageStatusItem(
		&self,

		id:&str,

		selector:&DocumentSelector,
	) -> Disposable {
		let Languages = selector
			.iter()
			.filter_map(|Filter| Filter.language.as_deref())
			.collect::<Vec<_>>()
			.join(",");

		Registration::Register(
			&self.store,
			&self.transport,
			"languageStatusItem",
			id,
			&Languages,
			"languages.createLanguageStatusItem",
			"languages.disposeLanguageStatusItem",
			"LanguageNamespace",
			"created language status item",
			"disposed language status item",
		)
	}

	/// Subscribe to diagnostics changes.
	pub fn OnDidChangeDiagnostics(&self) -> Disposable {
		Registration::Register(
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

	/// Register hover provider
	pub fn RegisterHoverProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("hover", &selector)
	}

	/// Register definition provider
	pub fn RegisterDefinitionProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("definition", &selector)
	}

	/// Register reference provider
	pub fn RegisterReferenceProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("references", &selector)
	}

	/// Register code actions provider
	pub fn RegisterCodeActionsProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("codeAction", &selector)
	}

	/// Register document highlight provider
	pub fn RegisterDocumentHighlightProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("documentHighlight", &selector)
	}

	/// Register document symbol provider
	pub fn RegisterDocumentSymbolProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("documentSymbol", &selector)
	}

	/// Register workspace symbol provider
	pub fn RegisterWorkspaceSymbolProvider(&self) -> Disposable {
		self.register("workspaceSymbol", &Vec::new())
	}

	/// Register rename provider
	pub fn RegisterRenameProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("rename", &selector)
	}

	/// Register document formatting provider
	pub fn RegisterDocumentFormattingEditProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("documentFormatting", &selector)
	}

	/// Register document range formatting provider
	pub fn RegisterDocumentRangeFormattingEditProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("documentRangeFormatting", &selector)
	}

	/// Register on-type formatting provider
	pub fn RegisterOnTypeFormattingEditProvider(
		&self,

		selector:DocumentSelector,

		_trigger_characters:Vec<String>,
	) -> Disposable {
		self.register("onTypeFormatting", &selector)
	}

	/// Register signature help provider
	pub fn RegisterSignatureHelpProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("signatureHelp", &selector)
	}

	/// Register code lens provider
	pub fn RegisterCodeLensProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("codeLens", &selector)
	}

	/// Register folding range provider
	pub fn RegisterFoldingRangeProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("foldingRange", &selector)
	}

	/// Register selection range provider
	pub fn RegisterSelectionRangeProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("selectionRange", &selector)
	}

	/// Register semantic tokens provider
	pub fn RegisterDocumentSemanticTokensProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("semanticTokens", &selector)
	}

	/// Register inlay hints provider
	pub fn RegisterInlayHintsProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("inlayHints", &selector)
	}

	/// Register type hierarchy provider
	pub fn RegisterTypeHierarchyProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("typeHierarchy", &selector)
	}

	/// Register call hierarchy provider
	pub fn RegisterCallHierarchyProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("callHierarchy", &selector)
	}

	/// Register linked editing range provider
	pub fn RegisterLinkedEditingRangeProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("linkedEditingRange", &selector)
	}

	/// Register declaration provider
	pub fn RegisterDeclarationProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("declaration", &selector)
	}

	/// Register implementation provider
	pub fn RegisterImplementationProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("implementation", &selector)
	}

	/// Register type definition provider
	pub fn RegisterTypeDefinitionProvider(
		&self,

		selector:DocumentSelector,
	) -> Disposable {
		self.register("typeDefinition", &selector)
	}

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

	/// Set language configuration
	pub fn SetLanguageConfiguration(&self, language:String) -> Disposable {
		self.register(
			"languageConfiguration",
			&vec![DocumentFilter {
				language:Some(language),
				scheme:None,
				pattern:None,
			}],
		)
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	/// A language + scheme filter scores 10 for a matching document and 0 for
	/// a mismatched language or scheme.
	#[test]
	fn MatchScoresLanguageAndScheme() {
		let Namespace = LanguageNamespace::new();

		let Selector:DocumentSelector = vec![DocumentFilter {
			language:Some("rust".to_string()),

			scheme:Some("file".to_string()),

			pattern:None,
		}];

		assert_eq!(
			Namespace.Match(&Selector, "file:///tmp/main.rs", "rust"),
			10
		);

		assert_eq!(
			Namespace.Match(&Selector, "file:///tmp/main.rs", "python"),
			0
		);

		assert_eq!(
			Namespace.Match(&Selector, "untitled:Untitled-1", "rust"),
			0
		);
	}

	/// Primed languages are returned by the synchronous accessor.
	#[test]
	fn PrimeLanguagesFillsCache() {
		let Namespace = LanguageNamespace::new();

		Namespace.PrimeLanguages(vec!["rust".to_string(), "water".to_string()]);

		assert_eq!(
			Namespace.GetLanguages(),
			vec!["rust".to_string(), "water".to_string()]
		);
	}
}
