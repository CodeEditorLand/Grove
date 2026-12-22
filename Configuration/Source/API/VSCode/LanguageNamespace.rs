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
//! - `SetLanguageConfiguration(<Language>) -> Disposable`: registers a
//!   `languageConfiguration` provider filtered to `<Language>`.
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

use std::sync::Arc;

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
}

impl Clone for LanguageNamespace {

	fn clone(&self) -> Self {
		Self { store:Arc::clone(&self.store), transport:self.transport.clone() }
	}
}

impl LanguageNamespace {

	/// Create a new LanguageNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}

	/// Create a new LanguageNamespace wired to a Mountain transport.
	/// Registrations are forwarded via `SendNoResponse` as JSON
	/// notifications.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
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
