//! # Host::APIBridge: the VS Code API bridge
//!
//! ## Contract
//!
//! - `new() -> Self`: builds an empty bridge over a local `VSCodeAPI` facade,
//!   runs `RegisterBuiltinMethods` and returns it.
//! - `NewWithTransport(<Transport>) -> Self`: the same over a
//!   `VSCodeAPI::NewWithTransport` facade, so built-in methods forward their
//!   notifications to Mountain.
//! - `RegisterBuiltinMethods` installs the full built-in surface: `env.*`,
//!   `commands.*`, `extensions.*`, `workspace.*`, `window.*`, `languages.*`,
//!   `tasks.*`, `debug.*`, `scm.*`, `comments.*`, `notebooks.*`, `lm.*`,
//!   `authentication.*`, `tests.*`, `chat.*` and `l10n.*`. Every name is
//!   dispatched through `DispatchBuiltin`, which calls the matching `VSCodeAPI`
//!   namespace (including async round-trips).
//! - The built-in surface includes `workspace.fs.*` (readFile/writeFile/stat/
//!   readDirectory/createDirectory/delete/rename/copy), `workspace.encode`/
//!   `decode`, `env.clipboard.readText`/`writeText`, `env.openExternal`,
//!   `env.asExternalUri`, `window.createTreeView`,
//!   `window.registerCustomEditorProvider`, the newer `lm.*` embedding/tool/
//!   ignored-file/MCP entries and the newer `notebooks.*` controller-detection/
//!   kernel-source-action entries.
//! - The built-in surface also includes `api.dispose` (bridge handle disposal)
//!   and `window.progress.report` / `window.progress.end` (progress ids minted
//!   by `window.withProgress`).
//! - Per-object built-ins operate on a handle returned by the matching
//!   create/register call: `window.outputChannel.*`, `window.terminal.*`,
//!   `window.webviewPanel.*`, `window.treeView.*`, `window.quickPick.*`,
//!   `window.inputBox.*`, `window.statusBarItem.*` and
//!   `languages.diagnosticCollection.*`. They update the handle's local state
//!   and forward to the matching namespace/transport where a handler exists.
//! - `env.createTelemetryLogger` returns a handle with
//!   `env.telemetryLogger.logUsage`, `logError`, `dispose`,
//!   `onDidChangeLogLevel` and `entries`; entries are stored in the bridge's
//!   telemetry log.
//! - Event built-ins (`*.onDid*`/`*.onWill*`) record the calling extension in
//!   `event_subscriptions`, call the namespace's `OnDid*` registration and
//!   return a handle object that retains its `Disposable`; disposing that
//!   handle removes the subscription and disposes the namespace registration.
//!   Provider-registration built-ins record `(method, id) -> extension_id` in
//!   `provider_registrations`, deriving the id from the first string argument,
//!   an `id`/`viewId`/`viewType` field, a selector's `language`, or a
//!   deterministic key when none is present.
//! - `commands.registerCommand` / `commands.registerTextEditorCommand` record
//!   `command id -> extension_id` and register a host-routed command marker
//!   locally (so `commands.getCommands` lists it and the registration is
//!   forwarded). `commands.executeCommand` routes a registered command to its
//!   extension's guest through `InvokeProviderCallback(method, id, "execute",
//!   args)` before falling back to Mountain; the marker callback itself is
//!   never executed, so a registered command can no longer shadow Mountain with
//!   a silent `null`.
//! - Create/register built-ins return a JSON handle object (`{ id, handle,
//!   method, dispose: true, ... }`), retain the returned `Disposable` in
//!   `handles` under the handle, and expose `api.dispose` to dispose one handle
//!   (or a list of handles). `RemoveExtension` purges an extension's
//!   subscriptions, provider registrations, commands and handles and disposes
//!   the retained handles when the extension deactivates.
//! - Every handle object also carries `methods`, mapping the guest-facing
//!   method names of that handle type to the per-object built-in names (for
//!   example `outputChannel` handle: `append` -> `window.outputChannel.append`)
//!   so the guest glue can dispatch with the handle as the first argument.
//!   Handle types without per-object built-ins carry an empty object.
//! - `SetEventDispatcher(Some(dispatcher))` wires a live-guest dispatcher:
//!   `EmitEvent(event, payload)` delivers the event to subscribed extensions
//!   through the dispatcher, and `InvokeProviderCallback(provider, id,
//!   callback, args)` routes a provider callback to the registering extension's
//!   guest through `GuestEventDispatcher::CallProvider`.
//! - `DispatchMountainProviderRequest(<Method>, <Args>)` is the transport
//!   adapter for Mountain's `$provide*`/`$prepare*`/`$resolve*`/`$release*`
//!   reverse requests: it maps the ext-host method name to the Grove provider
//!   registration built-in, reads the provider handle from the first argument
//!   (a string or an object with `handle`/`id`), and calls
//!   `InvokeProviderCallback(provider, handle, method, args)` so the
//!   registering guest's `on_request` receives the request. An unmapped method
//!   or a missing handle returns `Ok(None)`.
//! - `RegisterMethod(<Name>, <Description>, <Parameters>, <Returns>, <IsAsync>,
//!   <Handler>) -> Result<()>`: inserts or replaces a custom method, logging a
//!   warning when the name exists; replacing a built-in removes its built-in
//!   dispatch.
//! - `CreateContext(<ExtensionID>) -> Result<APIContext>`: creates a context
//!   with a fresh UUID id and updates `active_contexts`.
//! - `Call(<APICallRequest>) -> Result<APICallResponse>`: returns `success:
//!   false` for an unknown method; otherwise dispatches to the built-in or
//!   registered handler and maps its result into the response.
//! - `MUST` update `APIStats::total_calls`, `successful_calls` and
//!   `avg_latency_us` for every call that reaches `ExecuteMethod`.
//! - Refuses a call to an unregistered method when `api_methods` lacks the name
//!   (mechanism: `match` returning an error response).
//! - Refuses a method with no handler and no built-in when `ExecuteMethod`
//!   finds neither (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Custom handlers are synchronous: async work has to be spawned inside the
//!   handler or registered as a built-in.
//! - `workspace.getConfiguration` returns the cached section snapshot as a JSON
//!   object; live transport refresh is owned by `WorkspaceConfiguration`.
//! - Event delivery is host-driven: `EmitEvent` is called by the host when an
//!   event occurs; the built-ins themselves only record the subscription and
//!   forward the namespace registration. Without a wired dispatcher,
//!   `EmitEvent` returns an empty result list.
//! - Provider registrations are keyed by the derived provider id (first string
//!   argument, an `id`/`viewId`/`viewType` field, a selector's first
//!   `language`, or a deterministic JSON key for an unnamed selector); two
//!   providers that derive the same key overwrite the earlier routing entry.
//! - `InvokeProviderCallback` is the host-side entry point for provider
//!   callbacks (`languages.*` providers, `window.registerTreeDataProvider`,
//!   webview view providers, task providers, ...): it resolves the registering
//!   extension and sends a `provider` request through the guest dispatcher.
//!   `DispatchMountainProviderRequest` maps the Mountain ext-host method names
//!   (`$provideCompletionItems`, `$resolveCompletionItem`,
//!   `$releaseCompletionItems`, `$provideTreeChildren`, ...) to that entry
//!   point. The Grove transport here only carries guest -> Mountain calls, so
//!   the inbound transport still has to call `DispatchMountainProviderRequest`
//!   (or `ExtensionHost::DispatchMountainProviderRequest`) for a Mountain
//!   reverse request to reach a guest; no inbound request listener in this
//!   crate calls it yet. The adapter reads the provider handle from the first
//!   argument, so the handle a guest forwards to Mountain must be the Grove
//!   handle (or the derived registration id) recorded for that provider; a
//!   request carrying only a URI or an unrelated id resolves to no registration
//!   and returns `Ok(None)`. The mapping covers the ext-host
//!   `$provide*`/`$prepare*`/`$resolve*`/`$release*` provider methods listed in
//!   `Provider_Registration_Of`, not tree/webview/task/debug/notebook/
//!   comment/test callbacks that Mountain sends without a provider handle.
//! - The `VSCode` namespace facades (`API/VSCode/{Chat,Testing,SCM,Notebooks,`
//!   `Webview,Authentication}Namespace.rs`) are id/label/handle-lifecycle
//!   forwards only: they do not send provider objects, test items/runs/results,
//!   SCM resource groups/quick-diff providers, notebook
//!   content/cells/renderers, webview options/HTML/messages or auth
//!   sign-in/token storage to Mountain (each namespace's Limits says so).
//! - Per-object built-ins take the bridge handle as their first argument; the
//!   guest glue must map a returned handle object's methods to those built-in
//!   names. Quick-pick/input-box live-session events (`onDidAccept`,
//!   `onDidChangeValue`, ...) are not forwarded; their visible/value state is
//!   local to the bridge handle.
//! - Event subscription handles are keyed by the event method's derived id;
//!   disposing one handle removes the extension from that event's subscriber
//!   list even if it registered the same event more than once.

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::Result;
use base64::Engine;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	API::{
		Types::{
			CompletionItem::CompletionItem,
			Position::Position,
			TextDocumentIdentifier::TextDocumentIdentifier,
		},
		VSCode::{
			CompletionItemProvider::{
				CompletionContext::Struct as CompletionContext,
				CompletionItemProvider::Trait as CompletionItemProviderTrait,
			},
			Disposable::Disposable,
			DocumentSelector::Type as DocumentSelector,
			VSCodeAPI::VSCodeAPI,
			Workspace::WorkspaceFolder,
		},
	},
	Transport::Strategy::Transport,
	WASM::EventDispatcher::{EventDispatchResult, GuestEventDispatcher},
	dev_log,
};

/// Handler registered for one API method: `(extension_id, args) -> value`.
pub type APIHandler = Arc<
	dyn Fn(&str, &[serde_json::Value]) -> Result<serde_json::Value>
		+ Send
		+ Sync,
>;

/// Placeholder completion provider used by the
/// `languages.registerCompletionItemProvider` bridge built-in; the provider
/// object itself is not transported.
struct EmptyCompletionProvider;

impl CompletionItemProviderTrait for EmptyCompletionProvider {
	fn ProvideCompletionItems(
		&self,

		_document:TextDocumentIdentifier,

		_position:Position,

		_context:CompletionContext,

		_token:Option<String>,
	) -> Vec<CompletionItem> {
		Vec::new()
	}
}

/// API call request from an extension
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct APICallRequest {
	/// Extension ID
	pub extension_id:String,

	/// API method being called
	pub api_method:String,

	/// Function arguments
	pub arguments:Vec<serde_json::Value>,

	/// Correlation ID for async calls
	pub correlation_id:Option<String>,
}

/// API call response to an extension
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct APICallResponse {
	/// Success flag
	pub success:bool,

	/// Response data
	pub data:Option<serde_json::Value>,

	/// Error message (if failed)
	pub error:Option<String>,

	/// Correlation ID (echoed from request)
	pub correlation_id:Option<String>,
}

/// VS Code API call representation
pub struct APICall {
	/// Extension ID
	extension_id:String,

	/// API method
	api_method:String,

	/// Arguments
	arguments:Vec<serde_json::Value>,

	/// Timestamp
	timestamp:u64,
}

/// API method registration
pub struct APIMethodInfo {
	/// Method name
	name:String,

	/// Description
	description:String,

	/// Parameters schema (JSON Schema)
	parameters:Option<serde_json::Value>,

	/// Return type schema (JSON Schema)
	returns:Option<serde_json::Value>,

	/// Whether this method is async
	is_async:bool,

	/// Call count
	call_count:u64,

	/// Total execution time in microseconds
	total_time_us:u64,

	/// Registered handler function
	handler:Option<APIHandler>,

	/// Built-in dispatch name, if this method is backed by `DispatchBuiltin`.
	builtin:Option<String>,
}

/// One live handle returned to an extension by a create/register built-in.
struct BridgeHandle {
	/// Built-in method that created the handle.
	method:String,

	/// Extension that owns the handle.
	extension_id:String,

	/// The view/provider/command id the handle was created for.
	id:String,

	/// Namespace registration to dispose when the handle is disposed.
	disposable:Disposable,

	/// Creation data exposed to per-object built-ins (name, view id, options).
	data:serde_json::Value,

	/// Mutable local state for per-object built-ins (items, visibility,
	/// value).
	state:Arc<std::sync::Mutex<serde_json::Value>>,
}

/// VS Code API bridge for Grove
pub struct APIBridgeImpl {
	/// Registered API methods
	api_methods:Arc<BBTreeMap<String, APIMethodInfo>>,

	/// API call statistics
	stats:Arc<RwLock<APIStats>>,

	/// Active API contexts
	contexts:Arc<BBTreeMap<String, APIContext>>,

	/// VS Code API facade the built-in methods call into
	api:Arc<VSCodeAPI>,

	/// Live-guest event dispatcher, when a host wired one.
	event_dispatcher:Arc<std::sync::RwLock<Option<Arc<GuestEventDispatcher>>>>,

	/// Extensions subscribed to host events, keyed by API event method.
	event_subscriptions:Arc<BBTreeMap<String, Vec<String>>>,

	/// Extensions that registered a provider, keyed by `method:id`.
	provider_registrations:Arc<BBTreeMap<String, String>>,

	/// Commands registered through the bridge, keyed by command id.
	command_registrations:Arc<BBTreeMap<String, String>>,

	/// Text-editor commands registered through the bridge, keyed by command
	/// id.
	text_editor_command_registrations:Arc<BBTreeMap<String, String>>,

	/// Live handles returned by create/register built-ins, keyed by handle.
	handles:Arc<BBTreeMap<String, BridgeHandle>>,

	/// Telemetry entries recorded through `env.createTelemetryLogger` handles.
	telemetry_events:Arc<std::sync::Mutex<Vec<serde_json::Value>>>,
}

/// API statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct APIStats {
	/// Total number of API calls
	pub total_calls:u64,

	/// Number of successful calls
	pub successful_calls:u64,

	/// Number of failed calls
	pub failed_calls:u64,

	/// Average latency in microseconds
	pub avg_latency_us:u64,

	/// Number of active contexts
	pub active_contexts:usize,
}

/// API context representing an extension's API session
#[derive(Debug, Clone)]
pub struct APIContext {
	/// Extension ID
	pub extension_id:String,

	/// Context ID
	pub context_id:String,

	/// Workspace folder
	pub workspace_folder:Option<String>,

	/// Active editor
	pub active_editor:Option<String>,

	/// Selection ranges
	pub selections:Vec<Selection>,

	/// Context creation timestamp
	pub created_at:u64,
}

/// Text selection range
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Selection {
	/// Starting line number (0-based)
	pub start_line:u32,

	/// Starting character offset (0-based)
	pub start_character:u32,

	/// Ending line number (0-based)
	pub end_line:u32,

	/// Ending character offset (0-based)
	pub end_character:u32,
}

impl Default for Selection {
	fn default() -> Self {
		Self { end_character:0, end_line:0, start_character:0, start_line:0 }
	}
}

/// Extract a string argument or fail naming the method.
fn Arg_Str(
	Args:&[serde_json::Value],

	Index:usize,

	Method:&str,
) -> Result<String> {
	Args.get(Index)
		.and_then(serde_json::Value::as_str)
		.map(String::from)
		.ok_or_else(|| {
			anyhow::anyhow!("{} needs a string argument {}", Method, Index)
		})
}

/// Extract a string argument or return `Default`.
fn Arg_Str_Or(Args:&[serde_json::Value], Index:usize, Default:&str) -> String {
	Args.get(Index)
		.and_then(serde_json::Value::as_str)
		.map(String::from)
		.unwrap_or_else(|| Default.to_string())
}

/// Extract a URI argument: a string or an object with `uri`/`fsPath`/`path`.
fn Arg_Uri(
	Args:&[serde_json::Value],

	Index:usize,

	Method:&str,
) -> Result<String> {
	match Args.get(Index) {
		Some(serde_json::Value::String(Uri)) => Ok(Uri.clone()),

		Some(serde_json::Value::Object(Object)) => {
			Object
				.get("uri")
				.or_else(|| Object.get("fsPath"))
				.or_else(|| Object.get("path"))
				.and_then(serde_json::Value::as_str)
				.map(String::from)
				.ok_or_else(|| {
					anyhow::anyhow!("{} needs a uri argument {}", Method, Index)
				})
		},

		_ => {
			Err(anyhow::anyhow!(
				"{} needs a string or object argument {}",
				Method,
				Index
			))
		},
	}
}

/// Extract a string or array-of-strings argument as `Option<String>`.
fn Arg_Stringish(Args:&[serde_json::Value], Index:usize) -> Option<String> {
	match Args.get(Index) {
		Some(serde_json::Value::String(Text)) => Some(Text.clone()),

		Some(serde_json::Value::Array(Items)) => {
			let Parts:Vec<String> = Items
				.iter()
				.filter_map(|Item| Item.as_str().map(String::from))
				.collect();

			if Parts.is_empty() { None } else { Some(Parts.join(",")) }
		},

		_ => None,
	}
}

/// Extract an argument as `Vec<String>`, accepting a string or an array of
/// strings/objects with a `label` field.
fn Arg_Strings(Args:&[serde_json::Value], Index:usize) -> Vec<String> {
	match Args.get(Index) {
		Some(serde_json::Value::String(Text)) => vec![Text.clone()],

		Some(serde_json::Value::Array(Items)) => {
			Items
				.iter()
				.filter_map(|Item| {
					match Item {
						serde_json::Value::String(Text) => Some(Text.clone()),

						serde_json::Value::Object(Object) => {
							Object
								.get("label")
								.or_else(|| Object.get("value"))
								.and_then(serde_json::Value::as_str)
								.map(String::from)
						},

						_ => None,
					}
				})
				.collect()
		},

		_ => Vec::new(),
	}
}

/// Extract an item argument as JSON values: a single string/object or an
/// array of items. Keeps object fields (description, detail, picked) intact
/// for `quickInput:showQuickPick`.
fn Arg_Items(Args:&[serde_json::Value], Index:usize) -> Vec<serde_json::Value> {
	match Args.get(Index) {
		Some(serde_json::Value::Array(Items)) => Items.clone(),

		Some(serde_json::Value::String(_))
		| Some(serde_json::Value::Object(_)) => vec![Args[Index].clone()],

		_ => Vec::new(),
	}
}

/// Unwrap a dialog options argument: either the options object itself or a
/// `{ options: ... }` wrapper.
fn Unwrap_Options(Args:&[serde_json::Value]) -> serde_json::Value {
	match Args.first() {
		Some(serde_json::Value::Object(Object)) => {
			Object
				.get("options")
				.cloned()
				.unwrap_or_else(|| serde_json::Value::Object(Object.clone()))
		},

		Some(Value) => Value.clone(),

		None => serde_json::Value::Null,
	}
}

/// Extract a URI and language id from a document argument.
fn Arg_Document(Args:&[serde_json::Value], Index:usize) -> (String, String) {
	match Args.get(Index) {
		Some(serde_json::Value::String(Uri)) => (Uri.clone(), String::new()),

		Some(serde_json::Value::Object(Object)) => {
			let Uri = Object
				.get("uri")
				.and_then(|Uri| {
					match Uri {
						serde_json::Value::String(Text) => Some(Text.clone()),

						serde_json::Value::Object(Map) => {
							Map.get("fsPath")
								.or_else(|| Map.get("path"))
								.and_then(serde_json::Value::as_str)
								.map(String::from)
						},

						_ => None,
					}
				})
				.unwrap_or_default();

			let Language = Object
				.get("languageId")
				.or_else(|| Object.get("language"))
				.and_then(serde_json::Value::as_str)
				.unwrap_or("")
				.to_string();

			(Uri, Language)
		},

		_ => (String::new(), String::new()),
	}
}

/// Parse a selector argument, defaulting to an empty selector.
fn Arg_Selector(Args:&[serde_json::Value], Index:usize) -> DocumentSelector {
	match Args.get(Index) {
		Some(Value) => {
			serde_json::from_value::<DocumentSelector>(Value.clone())
				.unwrap_or_default()
		},

		None => Vec::new(),
	}
}

/// Extract an array argument.
fn Arg_Array(Args:&[serde_json::Value], Index:usize) -> Vec<serde_json::Value> {
	match Args.get(Index) {
		Some(serde_json::Value::Array(Items)) => Items.clone(),

		_ => Vec::new(),
	}
}

/// Derive the id a provider registration is keyed by.
///
/// VS Code provider registrations are not uniform: `window.createTreeView`
/// and the namespace `register*` methods take a string id first, while
/// `languages.register*Provider` takes a selector object or array first. The
/// selector's first `language` is used as the key when present; otherwise a
/// fresh handle is minted so the registration still has a unique key and the
/// returned handle can route callbacks back to the guest.
fn Arg_Provider_Id(Args:&[serde_json::Value], Method:&str) -> String {
	if let Ok(ID) = Arg_Str(Args, 0, Method) {
		return ID;
	}

	match Args.first() {
		Some(serde_json::Value::Object(Object)) => {
			if let Some(ID) = Object
				.get("id")
				.or_else(|| Object.get("viewId"))
				.or_else(|| Object.get("viewType"))
				.and_then(serde_json::Value::as_str)
			{
				return ID.to_string();
			}

			if let Some(Language) = Object
				.get("language")
				.or_else(|| Object.get("languageId"))
				.and_then(serde_json::Value::as_str)
			{
				return Language.to_string();
			}

			return format!(
				"{}-{}",
				Method,
				serde_json::to_string(&serde_json::Value::Object(
					Object.clone()
				))
				.unwrap_or_default()
			);
		},

		Some(serde_json::Value::Array(Items)) => {
			for Item in Items {
				if let Some(Object) = Item.as_object() {
					if let Some(Language) = Object
						.get("language")
						.or_else(|| Object.get("languageId"))
						.and_then(serde_json::Value::as_str)
					{
						return Language.to_string();
					}
				}
			}

			return format!(
				"{}-{}",
				Method,
				serde_json::to_string(&serde_json::Value::Array(Items.clone()))
					.unwrap_or_default()
			);
		},

		_ => {},
	}

	format!("{}-default", Method)
}

/// Map a Mountain ext-host provider request method to the Grove
/// provider-registration built-in that owns its callback routing.
///
/// The callback name passed to the guest is the original `$...` method name,
/// so guest glue can dispatch it the same way it handles the ext-host
/// protocol. Unknown methods return `None`.
pub fn Provider_Registration_Of(Method:&str) -> Option<&'static str> {
	Some(match Method {
		"$provideCompletionItems"
		| "$resolveCompletionItem"
		| "$releaseCompletionItems" => "languages.registerCompletionItemProvider",

		"$provideHover" | "$releaseHover" => "languages.registerHoverProvider",

		"$provideSignatureHelp" | "$releaseSignatureHelp" => {
			"languages.registerSignatureHelpProvider"
		},

		"$provideDefinition" => "languages.registerDefinitionProvider",

		"$provideTypeDefinition" => "languages.registerTypeDefinitionProvider",

		"$provideImplementation" => "languages.registerImplementationProvider",

		"$provideReferences" => "languages.registerReferenceProvider",

		"$provideDocumentHighlights" => {
			"languages.registerDocumentHighlightProvider"
		},

		"$provideDocumentSymbols" => "languages.registerDocumentSymbolProvider",

		"$provideWorkspaceSymbols"
		| "$resolveWorkspaceSymbol"
		| "$releaseWorkspaceSymbols" => "languages.registerWorkspaceSymbolProvider",

		"$provideCodeActions"
		| "$resolveCodeAction"
		| "$releaseCodeActions" => "languages.registerCodeActionsProvider",

		"$provideCodeLenses" | "$resolveCodeLens" | "$releaseCodeLenses" => {
			"languages.registerCodeLensProvider"
		},

		"$provideDocumentFormattingEdits" => {
			"languages.registerDocumentFormattingEditProvider"
		},

		"$provideDocumentRangeFormattingEdits"
		| "$provideDocumentRangesFormattingEdits" => {
			"languages.registerDocumentRangeFormattingEditProvider"
		},

		"$provideOnTypeFormattingEdits" => {
			"languages.registerOnTypeFormattingEditProvider"
		},

		"$provideRenameEdits" | "$resolveRenameLocation" => {
			"languages.registerRenameProvider"
		},

		"$provideDocumentLinks"
		| "$resolveDocumentLink"
		| "$releaseDocumentLinks" => "languages.registerDocumentLinkProvider",

		"$provideDocumentColors" | "$provideColorPresentations" => {
			"languages.registerColorProvider"
		},

		"$provideFoldingRanges" => "languages.registerFoldingRangeProvider",

		"$provideDeclaration" => "languages.registerDeclarationProvider",

		"$provideSelectionRanges" => "languages.registerSelectionRangeProvider",

		"$provideInlayHints" | "$resolveInlayHint" | "$releaseInlayHints" => {
			"languages.registerInlayHintsProvider"
		},

		"$provideDocumentSemanticTokens" | "$releaseDocumentSemanticTokens" => {
			"languages.registerDocumentSemanticTokensProvider"
		},

		"$provideDocumentRangeSemanticTokens" => {
			"languages.registerDocumentRangeSemanticTokensProvider"
		},

		"$provideLinkedEditingRanges" => {
			"languages.registerLinkedEditingRangeProvider"
		},

		"$provideEvaluatableExpression" => {
			"languages.registerEvaluatableExpressionProvider"
		},

		"$provideInlineValues" => "languages.registerInlineValuesProvider",

		"$providePasteEdits"
		| "$prepareDocumentPaste"
		| "$resolvePasteEdit"
		| "$releasePasteEdits" => "languages.registerDocumentPasteEditProvider",

		"$provideDocumentOnDropEdits"
		| "$resolveDropEdit"
		| "$releaseDocumentOnDropEdits" => {
			"languages.registerDocumentDropEditProvider"
		},

		"$provideInlineCompletions" => {
			"languages.registerInlineCompletionItemProvider"
		},

		"$provideMultiDocumentHighlights" => {
			"languages.registerMultiDocumentHighlightProvider"
		},

		"$provideNewSymbolNames" => "languages.registerNewSymbolNamesProvider",

		"$provideStructuralDiff" => "languages.registerStructuralDiffProvider",

		"$prepareCallHierarchy"
		| "$provideCallHierarchyIncomingCalls"
		| "$provideCallHierarchyOutgoingCalls"
		| "$releaseCallHierarchy" => "languages.registerCallHierarchyProvider",

		"$prepareTypeHierarchy"
		| "$provideTypeHierarchySubtypes"
		| "$provideTypeHierarchySupertypes"
		| "$releaseTypeHierarchy" => "languages.registerTypeHierarchyProvider",

		"$provideFileDecoration" => "window.registerFileDecorationProvider",

		"$provideTreeChildren" => "window.registerTreeDataProvider",

		"$provideTextDocumentContent" => {
			"workspace.registerTextDocumentContentProvider"
		},

		_ => return None,
	})
}

/// Read the provider handle from the first argument of a Mountain provider
/// request: a non-empty string, or an object carrying `handle`,
/// `providerHandle`, `viewId` or `id`.
fn Provider_Request_Handle(Args:&serde_json::Value) -> Option<String> {
	let First = match Args {
		serde_json::Value::Array(Items) => Items.first()?,

		serde_json::Value::Object(Object) => {
			Object
				.get("args")
				.and_then(serde_json::Value::as_array)
				.and_then(|Items| Items.first())
				.unwrap_or(Args)
		},

		_ => Args,
	};

	match First {
		serde_json::Value::String(Handle) if !Handle.is_empty() => {
			Some(Handle.clone())
		},

		serde_json::Value::Object(Object) => {
			Object
				.get("handle")
				.or_else(|| Object.get("providerHandle"))
				.or_else(|| Object.get("viewId"))
				.or_else(|| Object.get("id"))
				.and_then(serde_json::Value::as_str)
				.filter(|Handle| !Handle.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}

/// Normalize a Mountain provider request's arguments into the positional
/// array passed to the guest: an array is kept, an object with an `args`
/// array uses it, and any other value is wrapped in a one-element array.
fn Provider_Request_Arguments(Args:&serde_json::Value) -> serde_json::Value {
	match Args {
		serde_json::Value::Array(Items) => {
			serde_json::Value::Array(Items.clone())
		},

		serde_json::Value::Object(Object) => {
			match Object.get("args") {
				Some(serde_json::Value::Array(Items)) => {
					serde_json::Value::Array(Items.clone())
				},

				_ => serde_json::Value::Array(vec![Args.clone()]),
			}
		},

		Other => serde_json::Value::Array(vec![Other.clone()]),
	}
}

/// Extract one or many handle ids from a dispose argument.
fn Arg_Handles(Args:&[serde_json::Value]) -> Vec<String> {
	match Args.first() {
		Some(serde_json::Value::String(Handle)) => vec![Handle.clone()],

		Some(serde_json::Value::Array(Items)) => {
			Items
				.iter()
				.filter_map(|Item| {
					match Item {
						serde_json::Value::String(Handle) => {
							Some(Handle.clone())
						},

						serde_json::Value::Object(Object) => {
							Object
								.get("handle")
								.or_else(|| Object.get("id"))
								.and_then(serde_json::Value::as_str)
								.map(String::from)
						},

						_ => None,
					}
				})
				.collect()
		},

		Some(serde_json::Value::Object(Object)) => {
			Object
				.get("handle")
				.or_else(|| Object.get("id"))
				.and_then(serde_json::Value::as_str)
				.map(|Handle| vec![Handle.to_string()])
				.unwrap_or_default()
		},

		_ => Vec::new(),
	}
}

/// The guest-facing method names of one handle type mapped to the per-object
/// built-in names that implement them (each built-in takes the bridge handle as
/// its first argument). Empty for handle types without per-object built-ins.
fn Handle_Methods(Method:&str) -> serde_json::Value {
	let (Prefix, Methods):(&str, &[(&str, &str)]) = match Method {
		"window.createOutputChannel" => {
			(
				"window.outputChannel",
				&[
					("append", "append"),
					("appendLine", "appendLine"),
					("show", "show"),
					("hide", "hide"),
					("clear", "clear"),
					("dispose", "dispose"),
				],
			)
		},

		"window.createTerminal" => {
			(
				"window.terminal",
				&[
					("sendText", "sendText"),
					("show", "show"),
					("hide", "hide"),
					("dispose", "dispose"),
				],
			)
		},

		"window.createWebviewPanel" => {
			(
				"window.webviewPanel",
				&[
					("postMessage", "postMessage"),
					("reveal", "reveal"),
					("dispose", "dispose"),
				],
			)
		},

		"window.createTreeView" => {
			("window.treeView", &[("reveal", "reveal"), ("dispose", "dispose")])
		},

		"window.createQuickPick" => {
			(
				"window.quickPick",
				&[
					("setItems", "setItems"),
					("setActiveItems", "setActiveItems"),
					("show", "show"),
					("hide", "hide"),
					("accept", "accept"),
					("dispose", "dispose"),
				],
			)
		},

		"window.createInputBox" => {
			(
				"window.inputBox",
				&[
					("setValue", "setValue"),
					("show", "show"),
					("hide", "hide"),
					("accept", "accept"),
					("dispose", "dispose"),
				],
			)
		},

		"window.createStatusBarItem" => {
			(
				"window.statusBarItem",
				&[
					("setText", "setText"),
					("show", "show"),
					("hide", "hide"),
					("dispose", "dispose"),
				],
			)
		},

		"languages.createDiagnosticCollection" => {
			(
				"languages.diagnosticCollection",
				&[
					("set", "set"),
					("delete", "delete"),
					("clear", "clear"),
					("dispose", "dispose"),
				],
			)
		},

		"env.createTelemetryLogger" => {
			(
				"env.telemetryLogger",
				&[
					("logUsage", "logUsage"),
					("logError", "logError"),
					("dispose", "dispose"),
					("onDidChangeLogLevel", "onDidChangeLogLevel"),
					("entries", "entries"),
				],
			)
		},

		_ => return serde_json::json!({}),
	};

	let mut Map = serde_json::Map::new();

	for (Guest, Builtin) in Methods {
		let _ = Map.insert(
			(*Guest).to_string(),
			serde_json::json!(format!("{Prefix}.{Builtin}")),
		);
	}

	serde_json::Value::Object(Map)
}

/// Extract a byte argument: an array of bytes, a base64 string or an object
/// with `base64`/`bytes`/`data`/`content`.
fn Arg_Bytes(
	Args:&[serde_json::Value],

	Index:usize,

	Method:&str,
) -> Result<Vec<u8>> {
	let Some(Value) = Args.get(Index) else {
		return Err(anyhow::anyhow!(
			"{} needs a byte argument {}",
			Method,
			Index
		));
	};

	ParseBytes(Value, Method)
}

/// Parse a byte payload from an array, base64 string or object.
fn ParseBytes(Value:&serde_json::Value, Method:&str) -> Result<Vec<u8>> {
	match Value {
		serde_json::Value::Array(Items) => {
			Items
				.iter()
				.map(|Item| {
					Item.as_u64()
						.and_then(|Byte| u8::try_from(Byte).ok())
						.ok_or_else(|| {
							anyhow::anyhow!(
								"{}: byte array contains a non-byte value",
								Method
							)
						})
				})
				.collect()
		},

		serde_json::Value::String(Text) => {
			base64::engine::general_purpose::STANDARD.decode(Text).map_err(
				|e| anyhow::anyhow!("{}: invalid base64: {}", Method, e),
			)
		},

		serde_json::Value::Object(Object) => {
			if let Some(serde_json::Value::String(Text)) = Object.get("base64")
			{
				base64::engine::general_purpose::STANDARD.decode(Text).map_err(
					|e| anyhow::anyhow!("{}: invalid base64: {}", Method, e),
				)
			} else if let Some(serde_json::Value::String(Text)) =
				Object.get("contentBase64")
			{
				base64::engine::general_purpose::STANDARD.decode(Text).map_err(
					|e| anyhow::anyhow!("{}: invalid base64: {}", Method, e),
				)
			} else if let Some(Inner) = Object.get("bytes") {
				ParseBytes(Inner, Method)
			} else if let Some(Inner) = Object.get("buffer") {
				ParseBytes(Inner, Method)
			} else if let Some(Inner) = Object.get("content") {
				ParseBytes(Inner, Method)
			} else if let Some(serde_json::Value::String(Text)) =
				Object.get("data")
			{
				base64::engine::general_purpose::STANDARD.decode(Text).map_err(
					|e| anyhow::anyhow!("{}: invalid base64: {}", Method, e),
				)
			} else {
				Err(anyhow::anyhow!(
					"{}: object has no base64/bytes/data/content field",
					Method
				))
			}
		},

		_ => {
			Err(anyhow::anyhow!(
				"{} needs a byte array, base64 string or object",
				Method
			))
		},
	}
}

impl APIBridgeImpl {
	/// Create a new API bridge over a local facade.
	pub fn new() -> Self { Self::WithAPI(Arc::new(VSCodeAPI::new())) }

	/// Create a new API bridge whose built-ins share `transport`.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self::WithAPI(Arc::new(VSCodeAPI::NewWithTransport(transport)))
	}

	/// Shared constructor over one facade.
	fn WithAPI(api:Arc<VSCodeAPI>) -> Self {
		let bridge = Self {
			api,

			api_methods:Arc::new(BBTreeMap::new()),

			contexts:Arc::new(BBTreeMap::new()),

			command_registrations:Arc::new(BBTreeMap::new()),

			event_dispatcher:Arc::new(std::sync::RwLock::new(None)),

			event_subscriptions:Arc::new(BBTreeMap::new()),

			handles:Arc::new(BBTreeMap::new()),

			provider_registrations:Arc::new(BBTreeMap::new()),

			stats:Arc::new(RwLock::new(APIStats::default())),

			telemetry_events:Arc::new(std::sync::Mutex::new(Vec::new())),

			text_editor_command_registrations:Arc::new(BBTreeMap::new()),
		};

		bridge.RegisterBuiltinMethods();

		bridge
	}

	/// Register every built-in method name with the shared dispatcher.
	fn RegisterBuiltinMethods(&self) {
		let Methods = [
			("api.dispose", "Dispose one or more API handles"),
			("env.appName", "Product name of the host"),
			("env.appRoot", "Application root path"),
			("env.appHost", "Application host kind"),
			("env.language", "Display language"),
			("env.machineId", "Machine identifier"),
			("env.sessionId", "Session identifier"),
			("env.remoteName", "Remote authority name"),
			("env.shell", "Default shell"),
			("env.uiKind", "UI kind"),
			("env.uriScheme", "URI scheme"),
			("env.logLevel", "Current log level"),
			("env.isMac", "Whether the host OS is macOS"),
			("env.isWindows", "Whether the host OS is Windows"),
			("env.isLinux", "Whether the host OS is Linux"),
			("env.isNewAppInstall", "Whether this is a new install"),
			("env.isTelemetryEnabled", "Whether telemetry is enabled"),
			("env.isPortable", "Whether the app is portable"),
			("env.isWeb", "Whether this is a web host"),
			("env.isMobile", "Whether this is a mobile host"),
			("env.getEnvVar", "Read one environment variable"),
			("env.createTelemetryLogger", "Create a telemetry logger"),
			("env.clipboard.readText", "Read the clipboard as text"),
			("env.clipboard.writeText", "Write text to the clipboard"),
			("env.openExternal", "Open a URI externally"),
			("env.asExternalUri", "Resolve a URI for external use"),
			("commands.executeCommand", "Execute a command"),
			("commands.registerCommand", "Register a command"),
			(
				"commands.registerTextEditorCommand",
				"Register an editor command",
			),
			("commands.getCommands", "List registered commands"),
			("extensions.all", "All registered extensions"),
			("extensions.getExtension", "One extension by id"),
			("extensions.onDidChange", "Subscribe to extension changes"),
			("workspace.workspaceFolders", "Cached workspace folders"),
			("workspace.asRelativePath", "Path relative to the workspace"),
			("workspace.getConfiguration", "Configuration section snapshot"),
			("workspace.encode", "Encode text to bytes"),
			("workspace.decode", "Decode bytes to text"),
			("workspace.fs.readFile", "Read a file"),
			("workspace.fs.writeFile", "Write a file"),
			("workspace.fs.stat", "Stat a file"),
			("workspace.fs.readDirectory", "List a directory"),
			("workspace.fs.createDirectory", "Create a directory"),
			("workspace.fs.delete", "Delete a file or directory"),
			("workspace.fs.rename", "Rename a file or directory"),
			("workspace.fs.copy", "Copy a file or directory"),
			("workspace.findFiles", "Find files"),
			("workspace.openTextDocument", "Open a text document"),
			("workspace.applyEdit", "Apply a workspace edit"),
			("workspace.getWorkspaceFolder", "Workspace folder for a URI"),
			("workspace.name", "Workspace name"),
			("workspace.rootPath", "Workspace root path"),
			("workspace.workspaceFile", "Workspace file path"),
			("workspace.isTrusted", "Whether the workspace is trusted"),
			("workspace.textDocuments", "Open text documents"),
			("workspace.save", "Save a document"),
			("workspace.saveAll", "Save all documents"),
			("workspace.saveAs", "Save a document under a new path"),
			("workspace.openNotebookDocument", "Open a notebook document"),
			("workspace.updateWorkspaceFolders", "Update workspace folders"),
			(
				"workspace.registerTextDocumentContentProvider",
				"Register a content provider",
			),
			(
				"workspace.registerFileSystemProvider",
				"Register a file-system provider",
			),
			(
				"workspace.registerNotebookSerializer",
				"Register a notebook serializer",
			),
			("workspace.registerTaskProvider", "Register a task provider"),
			(
				"workspace.registerTimelineProvider",
				"Register a timeline provider",
			),
			(
				"workspace.registerWorkspaceTimelineProvider",
				"Register a workspace timeline provider",
			),
			(
				"workspace.createFileSystemWatcher",
				"Create a file-system watcher",
			),
			(
				"workspace.onDidChangeTextDocument",
				"Subscribe to text-document changes",
			),
			(
				"workspace.onDidOpenTextDocument",
				"Subscribe to text-document opens",
			),
			(
				"workspace.onDidCloseTextDocument",
				"Subscribe to text-document closes",
			),
			(
				"workspace.onDidSaveTextDocument",
				"Subscribe to text-document saves",
			),
			(
				"workspace.onWillSaveTextDocument",
				"Subscribe to will-save events",
			),
			(
				"workspace.onDidChangeConfiguration",
				"Subscribe to configuration changes",
			),
			(
				"workspace.onDidChangeWorkspaceFolders",
				"Subscribe to folder changes",
			),
			("workspace.onDidCreateFiles", "Subscribe to file creation"),
			("workspace.onDidDeleteFiles", "Subscribe to file deletion"),
			("workspace.onDidRenameFiles", "Subscribe to file renames"),
			("workspace.onWillCreateFiles", "Subscribe to will-create events"),
			("workspace.onWillDeleteFiles", "Subscribe to will-delete events"),
			("workspace.onWillRenameFiles", "Subscribe to will-rename events"),
			("workspace.onDidGrantWorkspaceTrust", "Subscribe to trust grants"),
			(
				"workspace.onDidChangeNotebookDocument",
				"Subscribe to notebook changes",
			),
			(
				"workspace.onDidOpenNotebookDocument",
				"Subscribe to notebook opens",
			),
			(
				"workspace.onDidCloseNotebookDocument",
				"Subscribe to notebook closes",
			),
			(
				"workspace.onDidSaveNotebookDocument",
				"Subscribe to notebook saves",
			),
			(
				"workspace.onWillSaveNotebookDocument",
				"Subscribe to will-save notebook events",
			),
			("window.showInformationMessage", "Show an information message"),
			("window.showWarningMessage", "Show a warning message"),
			("window.showErrorMessage", "Show an error message"),
			("window.showQuickPick", "Show a quick pick"),
			("window.showInputBox", "Show an input box"),
			("window.showOpenDialog", "Show an open dialog"),
			("window.showSaveDialog", "Show a save dialog"),
			(
				"window.showWorkspaceFolderPick",
				"Show a workspace folder picker",
			),
			("window.showTextDocument", "Show a text document"),
			("window.showNotebookDocument", "Show a notebook document"),
			("window.createOutputChannel", "Create an output channel"),
			("window.createTerminal", "Create a terminal"),
			("window.createWebviewPanel", "Create a webview panel"),
			("window.createStatusBarItem", "Create a status-bar item"),
			("window.setStatusBarMessage", "Show a status-bar message"),
			("window.withProgress", "Show progress"),
			("window.progress.report", "Report progress for a progress handle"),
			("window.progress.end", "End a progress handle"),
			(
				"window.outputChannel.append",
				"Append text to an output channel handle",
			),
			(
				"window.outputChannel.appendLine",
				"Append a line to an output channel handle",
			),
			("window.outputChannel.show", "Show an output channel handle"),
			("window.outputChannel.hide", "Hide an output channel handle"),
			("window.outputChannel.clear", "Clear an output channel handle"),
			(
				"window.outputChannel.dispose",
				"Dispose an output channel handle",
			),
			("window.terminal.sendText", "Send text to a terminal handle"),
			("window.terminal.show", "Show a terminal handle"),
			("window.terminal.hide", "Hide a terminal handle"),
			("window.terminal.dispose", "Dispose a terminal handle"),
			(
				"window.webviewPanel.postMessage",
				"Post a message to a webview panel handle",
			),
			("window.webviewPanel.reveal", "Reveal a webview panel handle"),
			("window.webviewPanel.dispose", "Dispose a webview panel handle"),
			("window.treeView.reveal", "Reveal a tree view handle item"),
			("window.treeView.dispose", "Dispose a tree view handle"),
			("window.quickPick.setItems", "Set items on a quick pick handle"),
			(
				"window.quickPick.setActiveItems",
				"Set active items on a quick pick handle",
			),
			("window.quickPick.show", "Show a quick pick handle"),
			("window.quickPick.hide", "Hide a quick pick handle"),
			("window.quickPick.accept", "Accept a quick pick handle"),
			("window.quickPick.dispose", "Dispose a quick pick handle"),
			(
				"window.inputBox.setValue",
				"Set the value of an input box handle",
			),
			("window.inputBox.show", "Show an input box handle"),
			("window.inputBox.hide", "Hide an input box handle"),
			("window.inputBox.accept", "Accept an input box handle"),
			("window.inputBox.dispose", "Dispose an input box handle"),
			(
				"window.statusBarItem.setText",
				"Set the text of a status-bar item handle",
			),
			("window.statusBarItem.show", "Show a status-bar item handle"),
			("window.statusBarItem.hide", "Hide a status-bar item handle"),
			(
				"window.statusBarItem.dispose",
				"Dispose a status-bar item handle",
			),
			(
				"languages.diagnosticCollection.set",
				"Set diagnostics on a diagnostic collection handle",
			),
			(
				"languages.diagnosticCollection.delete",
				"Delete diagnostics for a URI",
			),
			(
				"languages.diagnosticCollection.clear",
				"Clear a diagnostic collection handle",
			),
			(
				"languages.diagnosticCollection.dispose",
				"Dispose a diagnostic collection handle",
			),
			("env.telemetryLogger.logUsage", "Log a usage telemetry event"),
			("env.telemetryLogger.logError", "Log an error telemetry event"),
			(
				"env.telemetryLogger.dispose",
				"Dispose a telemetry logger handle",
			),
			(
				"env.telemetryLogger.onDidChangeLogLevel",
				"Subscribe to log-level changes",
			),
			("env.telemetryLogger.entries", "Read recorded telemetry entries"),
			("window.activeTextEditor", "Active text editor"),
			("window.visibleTextEditors", "Visible text editors"),
			("window.state", "Window state"),
			("window.activeColorTheme", "Active color theme"),
			("window.activeTerminal", "Active terminal"),
			("window.terminals", "All terminals"),
			(
				"window.registerWebviewViewProvider",
				"Register a webview view provider",
			),
			(
				"window.registerWebviewPanelSerializer",
				"Register a webview serializer",
			),
			("window.registerUriHandler", "Register a URI handler"),
			(
				"window.registerTreeDataProvider",
				"Register a tree data provider",
			),
			("window.createTreeView", "Create a tree view"),
			(
				"window.registerCustomEditorProvider",
				"Register a custom editor provider",
			),
			(
				"window.registerFileDecorationProvider",
				"Register a file decoration provider",
			),
			(
				"window.createTextEditorDecorationType",
				"Create a decoration type",
			),
			("window.createQuickPick", "Create a quick pick"),
			("window.createInputBox", "Create an input box"),
			(
				"window.registerTerminalProfileProvider",
				"Register a terminal profile provider",
			),
			(
				"window.registerTerminalLinkProvider",
				"Register a terminal link provider",
			),
			(
				"window.onDidChangeActiveTextEditor",
				"Subscribe to active editor changes",
			),
			(
				"window.onDidChangeVisibleTextEditors",
				"Subscribe to visible editor changes",
			),
			(
				"window.onDidChangeTextEditorSelection",
				"Subscribe to selection changes",
			),
			(
				"window.onDidChangeActiveColorTheme",
				"Subscribe to theme changes",
			),
			("window.onDidOpenTerminal", "Subscribe to terminal opens"),
			("window.onDidCloseTerminal", "Subscribe to terminal closes"),
			(
				"window.onDidChangeActiveTerminal",
				"Subscribe to active terminal changes",
			),
			(
				"window.onDidChangeTerminalState",
				"Subscribe to terminal state changes",
			),
			(
				"window.onDidChangeTerminalShellIntegration",
				"Subscribe to terminal shell-integration changes",
			),
			(
				"window.onDidStartTerminalShellExecution",
				"Subscribe to terminal shell-execution starts",
			),
			(
				"window.onDidEndTerminalShellExecution",
				"Subscribe to terminal shell-execution ends",
			),
			(
				"window.onDidChangeTextEditorVisibleRanges",
				"Subscribe to visible-range changes",
			),
			(
				"window.onDidChangeTextEditorOptions",
				"Subscribe to text-editor option changes",
			),
			(
				"window.onDidChangeTextEditorViewColumn",
				"Subscribe to view-column changes",
			),
			(
				"window.onDidChangeWindowState",
				"Subscribe to window state changes",
			),
			(
				"window.onDidChangeActiveNotebookEditor",
				"Subscribe to active notebook-editor changes",
			),
			(
				"window.onDidChangeVisibleNotebookEditors",
				"Subscribe to visible notebook-editor changes",
			),
			(
				"window.onDidChangeNotebookEditorSelection",
				"Subscribe to notebook-editor selection changes",
			),
			(
				"window.onDidChangeNotebookEditorVisibleRanges",
				"Subscribe to notebook-editor visible-range changes",
			),
			("languages.getLanguages", "List known languages"),
			("languages.match", "Match a selector against a document"),
			(
				"languages.createDiagnosticCollection",
				"Create a diagnostic collection",
			),
			(
				"languages.setLanguageConfiguration",
				"Set language configuration",
			),
			("languages.setTextDocumentLanguage", "Set a document language"),
			(
				"languages.createLanguageStatusItem",
				"Create a language status item",
			),
			(
				"languages.onDidChangeDiagnostics",
				"Subscribe to diagnostics changes",
			),
			(
				"languages.registerCompletionItemProvider",
				"Register a completion provider",
			),
			("languages.registerHoverProvider", "Register a hover provider"),
			(
				"languages.registerDefinitionProvider",
				"Register a definition provider",
			),
			(
				"languages.registerReferenceProvider",
				"Register a reference provider",
			),
			(
				"languages.registerCodeActionsProvider",
				"Register a code-action provider",
			),
			(
				"languages.registerDocumentHighlightProvider",
				"Register a highlight provider",
			),
			(
				"languages.registerDocumentSymbolProvider",
				"Register a symbol provider",
			),
			(
				"languages.registerWorkspaceSymbolProvider",
				"Register a workspace symbol provider",
			),
			("languages.registerRenameProvider", "Register a rename provider"),
			(
				"languages.registerDocumentFormattingEditProvider",
				"Register a formatting provider",
			),
			(
				"languages.registerDocumentRangeFormattingEditProvider",
				"Register a range formatting provider",
			),
			(
				"languages.registerOnTypeFormattingEditProvider",
				"Register an on-type formatting provider",
			),
			(
				"languages.registerSignatureHelpProvider",
				"Register a signature-help provider",
			),
			(
				"languages.registerCodeLensProvider",
				"Register a code-lens provider",
			),
			(
				"languages.registerFoldingRangeProvider",
				"Register a folding-range provider",
			),
			(
				"languages.registerSelectionRangeProvider",
				"Register a selection-range provider",
			),
			(
				"languages.registerDocumentSemanticTokensProvider",
				"Register a semantic-tokens provider",
			),
			(
				"languages.registerDocumentRangeSemanticTokensProvider",
				"Register a range semantic-tokens provider",
			),
			(
				"languages.registerInlayHintsProvider",
				"Register an inlay-hints provider",
			),
			(
				"languages.registerTypeHierarchyProvider",
				"Register a type-hierarchy provider",
			),
			(
				"languages.registerCallHierarchyProvider",
				"Register a call-hierarchy provider",
			),
			(
				"languages.registerLinkedEditingRangeProvider",
				"Register a linked-editing provider",
			),
			(
				"languages.registerDeclarationProvider",
				"Register a declaration provider",
			),
			(
				"languages.registerImplementationProvider",
				"Register an implementation provider",
			),
			(
				"languages.registerTypeDefinitionProvider",
				"Register a type-definition provider",
			),
			(
				"languages.registerDocumentLinkProvider",
				"Register a document-link provider",
			),
			("languages.registerColorProvider", "Register a color provider"),
			(
				"languages.registerDocumentDropEditProvider",
				"Register a drop-edit provider",
			),
			(
				"languages.registerDocumentPasteEditProvider",
				"Register a paste-edit provider",
			),
			(
				"languages.registerEvaluatableExpressionProvider",
				"Register an evaluatable-expression provider",
			),
			(
				"languages.registerInlineValuesProvider",
				"Register an inline-values provider",
			),
			(
				"languages.registerInlineCompletionItemProvider",
				"Register an inline-completion provider",
			),
			(
				"languages.registerMultiDocumentHighlightProvider",
				"Register a multi-document highlight provider",
			),
			(
				"languages.registerNewSymbolNamesProvider",
				"Register a new-symbol-names provider",
			),
			(
				"languages.registerStructuralDiffProvider",
				"Register a structural-diff provider",
			),
			("tasks.registerTaskProvider", "Register a task provider"),
			("tasks.executeTask", "Execute a task"),
			("tasks.fetchTasks", "Fetch tasks"),
			("tasks.taskExecutions", "List task executions"),
			("tasks.onDidStartTask", "Subscribe to task starts"),
			("tasks.onDidEndTask", "Subscribe to task ends"),
			("tasks.onDidStartTaskProcess", "Subscribe to task-process starts"),
			("tasks.onDidEndTaskProcess", "Subscribe to task-process ends"),
			(
				"debug.registerDebugConfigurationProvider",
				"Register a debug provider",
			),
			(
				"debug.registerDebugAdapterDescriptorFactory",
				"Register an adapter factory",
			),
			(
				"debug.registerDebugAdapterTrackerFactory",
				"Register a tracker factory",
			),
			("debug.startDebugging", "Start debugging"),
			("debug.stopDebugging", "Stop debugging"),
			("debug.activeDebugSession", "Active debug session"),
			("debug.activeDebugConsole", "Active debug console"),
			("debug.activeStackItem", "Active stack item"),
			("debug.breakpoints", "Current breakpoints"),
			("debug.addBreakpoints", "Add breakpoints"),
			("debug.removeBreakpoints", "Remove breakpoints"),
			("debug.asDebugSourceUri", "Convert a debug source to a URI"),
			("debug.onDidStartDebugSession", "Subscribe to debug starts"),
			("debug.onDidTerminateDebugSession", "Subscribe to debug ends"),
			("debug.onDidChangeBreakpoints", "Subscribe to breakpoint changes"),
			(
				"debug.onDidChangeActiveDebugSession",
				"Subscribe to active debug-session changes",
			),
			(
				"debug.onDidChangeActiveStackItem",
				"Subscribe to active stack-item changes",
			),
			(
				"debug.onDidReceiveDebugSessionCustomEvent",
				"Subscribe to custom debug-session events",
			),
			("scm.createSourceControl", "Create a source control"),
			("scm.inputBox", "Create an SCM input box"),
			("comments.createCommentController", "Create a comment controller"),
			(
				"notebooks.registerNotebookSerializer",
				"Register a notebook serializer",
			),
			(
				"notebooks.createNotebookController",
				"Create a notebook controller",
			),
			("notebooks.createRendererMessaging", "Create renderer messaging"),
			(
				"notebooks.registerNotebookCellStatusBarItemProvider",
				"Register a cell status bar provider",
			),
			(
				"notebooks.createNotebookControllerDetectionTask",
				"Create a controller detection task",
			),
			(
				"notebooks.registerKernelSourceActionProvider",
				"Register a kernel source action provider",
			),
			("lm.selectChatModels", "Select chat models"),
			("lm.tools", "List language-model tools"),
			("lm.invokeTool", "Invoke a language-model tool"),
			("lm.onDidChangeChatModels", "Subscribe to chat-model changes"),
			("lm.registerTool", "Register a language-model tool"),
			(
				"lm.registerMcpServerDefinitionProvider",
				"Register an MCP provider",
			),
			(
				"lm.registerLanguageModelChatProvider",
				"Register a chat model provider",
			),
			("lm.computeEmbeddings", "Compute embeddings"),
			("lm.embeddingModels", "List embedding models"),
			(
				"lm.registerEmbeddingsProvider",
				"Register an embeddings provider",
			),
			("lm.registerToolDefinition", "Register a tool definition"),
			("lm.fileIsIgnored", "Whether a file is ignored"),
			(
				"lm.registerIgnoredFileProvider",
				"Register an ignored-file provider",
			),
			("lm.mcpServerDefinitions", "List MCP server definitions"),
			(
				"lm.onDidChangeMcpServerDefinitions",
				"Subscribe to MCP server definition changes",
			),
			(
				"lm.onDidChangeEmbeddingModels",
				"Subscribe to embedding model changes",
			),
			(
				"lm.onDidChangeChatRequestTools",
				"Subscribe to chat request tool changes",
			),
			("authentication.getSession", "Get an authentication session"),
			("authentication.getAccounts", "Get authentication accounts"),
			(
				"authentication.onDidChangeSessions",
				"Subscribe to session changes",
			),
			(
				"authentication.registerAuthenticationProvider",
				"Register an auth provider",
			),
			("tests.createTestController", "Create a test controller"),
			("chat.createChatParticipant", "Create a chat participant"),
			("l10n.t", "Translate a message"),
			("l10n.bundle", "Get the localization bundle"),
			("l10n.uri", "Get the bundle URI"),
		];

		for (Name, Description) in Methods {
			let _ = self.api_methods.insert(
				Name.to_string(),
				APIMethodInfo {
					builtin:Some(Name.to_string()),

					call_count:0,

					description:Description.to_string(),

					handler:None,

					is_async:true,

					name:Name.to_string(),

					parameters:None,

					returns:None,

					total_time_us:0,
				},
			);
		}

		dev_log!("extensions", "Registered built-in VS Code API methods");
	}

	/// Whether `method` is an event subscription built-in.
	fn IsEventMethod(method:&str) -> bool {
		method.contains(".onDid") || method.contains(".onWill")
	}

	/// Whether `method` is a provider-registration built-in.
	fn IsProviderRegistration(method:&str) -> bool {
		method.contains(".register")
			|| method.starts_with("window.create")
			|| method.starts_with("scm.create")
			|| method.starts_with("comments.create")
			|| method.starts_with("notebooks.create")
			|| method.starts_with("tests.create")
			|| method.starts_with("chat.create")
	}

	/// Record one extension's subscription to an event built-in.
	fn RecordSubscription(&self, extension_id:&str, event:&str) {
		let Extension = extension_id.to_string();

		let _ = self.event_subscriptions.update_or_insert(
			event.to_string(),
			vec![Extension.clone()],
			|_, List, Fresh| {
				let _ = Fresh;

				if !List.contains(&Extension) {
					List.push(Extension.clone());
				}
			},
		);
	}

	/// Record one extension's provider registration for callback routing.
	fn RecordProviderRegistration(
		&self,

		extension_id:&str,

		method:&str,

		id:&str,
	) {
		let _ = self
			.provider_registrations
			.insert(format!("{}:{}", method, id), extension_id.to_string());
	}

	/// Retain one namespace `Disposable` under a fresh handle id.
	fn RetainHandle(
		&self,

		extension_id:&str,

		method:&str,

		id:&str,

		disposable:Disposable,

		data:serde_json::Value,
	) -> String {
		let Handle = format!("{}-{}", method, uuid::Uuid::new_v4());

		let _ = self.handles.insert(
			Handle.clone(),
			BridgeHandle {
				data:data.clone(),
				disposable,
				extension_id:extension_id.to_string(),
				id:id.to_string(),
				method:method.to_string(),
				state:Arc::new(std::sync::Mutex::new(data)),
			},
		);

		Handle
	}

	/// Retain a create/register result and build its JSON handle object.
	///
	/// The returned object carries the original `id`, a unique `handle`,
	/// the creating `method`, `dispose: true` and any extra fields the
	/// built-in exposes. Both `method:id` and `method:handle` are recorded for
	/// provider callback routing.
	fn Handle_Result(
		&self,

		extension_id:&str,

		method:&str,

		id:&str,

		disposable:Disposable,

		extra:serde_json::Value,
	) -> serde_json::Value {
		let Handle = self.RetainHandle(
			extension_id,
			method,
			id,
			disposable,
			extra.clone(),
		);

		self.RecordProviderRegistration(extension_id, method, id);

		self.RecordProviderRegistration(extension_id, method, &Handle);

		let mut Object = match extra {
			serde_json::Value::Object(Object) => Object,

			_ => serde_json::Map::new(),
		};

		let _ = Object.insert("dispose".to_string(), serde_json::json!(true));

		let _ = Object.insert("handle".to_string(), serde_json::json!(Handle));

		let _ = Object.insert("id".to_string(), serde_json::json!(id));

		let _ = Object.insert("method".to_string(), serde_json::json!(method));

		let Methods = Handle_Methods(method);

		if Methods.as_object().is_some_and(|Map| !Map.is_empty()) {
			let _ = Object.insert("methods".to_string(), Methods);
		}

		serde_json::Value::Object(Object)
	}

	/// Retain a provider registration under its derived provider id and return
	/// the JSON handle object.
	fn Provider_Handle(
		&self,

		extension_id:&str,

		method:&str,

		args:&[serde_json::Value],

		disposable:Disposable,
	) -> serde_json::Value {
		let ID = Arg_Provider_Id(args, method);

		self.Handle_Result(
			extension_id,
			method,
			&ID,
			disposable,
			serde_json::json!({}),
		)
	}

	/// Retain an event subscription's namespace `Disposable` under its derived
	/// event id and return the JSON handle object.
	fn Event_Handle(
		&self,

		extension_id:&str,

		method:&str,

		args:&[serde_json::Value],

		disposable:Disposable,
	) -> serde_json::Value {
		let ID = Arg_Provider_Id(args, method);

		self.Handle_Result(
			extension_id,
			method,
			&ID,
			disposable,
			serde_json::json!({}),
		)
	}

	/// Remove one extension from an event's subscriber list.
	fn RemoveSubscription(&self, extension_id:&str, event:&str) {
		let Subscribers =
			self.event_subscriptions.get_cloned(event).unwrap_or_default();

		let Remaining:Vec<String> = Subscribers
			.into_iter()
			.filter(|Subscriber| Subscriber != extension_id)
			.collect();

		if Remaining.is_empty() {
			let _ = self.event_subscriptions.remove(event);
		} else {
			let _ =
				self.event_subscriptions.insert(event.to_string(), Remaining);
		}
	}

	/// Remove one provider registration key when it still belongs to
	/// `extension_id`.
	fn RemoveProviderRegistration(
		&self,

		method:&str,

		id:&str,

		extension_id:&str,
	) {
		let Key = format!("{}:{}", method, id);

		if self.provider_registrations.get_cloned(&Key).as_deref()
			== Some(extension_id)
		{
			let _ = self.provider_registrations.remove(&Key);
		}
	}

	/// Dispose one live handle and undo the state it created.
	///
	/// Returns `false` for an unknown or already-disposed handle.
	pub fn DisposeHandle(&self, handle:&str) -> bool {
		let Some(Record) = self.handles.remove(handle) else {
			return false;
		};

		match Record.method.as_str() {
			"commands.registerCommand" => {
				let _ = self.command_registrations.remove(&Record.id);

				let _ = self.api.commands.UnregisterCommand(&Record.id);
			},

			"commands.registerTextEditorCommand" => {
				let _ =
					self.text_editor_command_registrations.remove(&Record.id);

				let _ = self.api.commands.UnregisterCommand(&Record.id);
			},

			_ => {},
		}

		if Self::IsEventMethod(&Record.method) {
			self.RemoveSubscription(&Record.extension_id, &Record.method);
		}

		self.RemoveProviderRegistration(
			&Record.method,
			&Record.id,
			&Record.extension_id,
		);

		self.RemoveProviderRegistration(
			&Record.method,
			handle,
			&Record.extension_id,
		);

		Record.disposable.dispose();

		true
	}

	/// Resolve a handle (or a bare id) to the id it was created for.
	fn Resolve_Handle_Id(&self, handle_or_id:&str) -> String {
		let mut Resolved = handle_or_id.to_string();

		let _ = self.handles.scan::<String, ()>(.., |Key, Record| {
			if Key.as_str() == handle_or_id {
				Resolved = Record.id.clone();
			}

			std::ops::ControlFlow::Continue(())
		});

		Resolved
	}

	/// Find the live handle created for `method` with target id `id`.
	fn Find_Handle(&self, method:&str, id:&str) -> Option<String> {
		let mut Found = None;

		let _ = self.handles.scan::<String, ()>(.., |Key, Record| {
			if Found.is_none()
				&& Record.method.as_str() == method
				&& Record.id.as_str() == id
			{
				Found = Some(Key.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		Found
	}

	/// Read a handle's method, target id, owner and creation data.
	fn Handle_Info(
		&self,

		handle:&str,
	) -> Option<(String, String, String, serde_json::Value)> {
		let mut Found = None;

		let _ = self.handles.scan::<String, ()>(.., |Key, Record| {
			if Key.as_str() == handle {
				Found = Some((
					Record.method.clone(),
					Record.id.clone(),
					Record.extension_id.clone(),
					Record.data.clone(),
				));
			}

			std::ops::ControlFlow::Continue(())
		});

		Found
	}

	/// Read a handle's mutable local state.
	fn Handle_State_Get(&self, handle:&str) -> Option<serde_json::Value> {
		let mut Found = None;

		let _ = self.handles.scan::<String, ()>(.., |Key, Record| {
			if Key.as_str() == handle {
				if let Ok(State) = Record.state.lock() {
					Found = Some((*State).clone());
				}
			}

			std::ops::ControlFlow::Continue(())
		});

		Found
	}

	/// Update a handle's mutable local state.
	fn Handle_State_Update(
		&self,

		handle:&str,

		update:impl FnOnce(&mut serde_json::Value),
	) -> bool {
		let mut Updated = false;

		let mut update = Some(update);

		let _ = self.handles.scan::<String, ()>(.., |Key, Record| {
			if Key.as_str() == handle {
				if let Ok(mut State) = Record.state.lock() {
					if let Some(Update) = update.take() {
						Update(&mut *State);

						Updated = true;
					}
				}
			}

			std::ops::ControlFlow::Continue(())
		});

		Updated
	}

	/// Call the extension guest's `on_request` directly with a request
	/// envelope. Returns `Ok(None)` when no dispatcher or guest handler exists.
	async fn Invoke_Guest(
		&self,

		extension_id:&str,

		request:&serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		let Dispatcher =
			self.event_dispatcher.read().ok().and_then(|Slot| Slot.clone());

		let Some(Dispatcher) = Dispatcher else {
			return Ok(None);
		};

		Dispatcher.CallGuest(extension_id, request).await
	}

	/// Commands registered through the bridge, sorted by id.
	pub fn GetBridgeCommands(&self) -> Vec<String> {
		let mut IDs:Vec<String> = Vec::new();

		let _ = self.command_registrations.scan::<String, ()>(.., |ID, _| {
			IDs.push(ID.clone());

			std::ops::ControlFlow::Continue(())
		});

		let _ = self.text_editor_command_registrations.scan::<String, ()>(
			..,
			|ID, _| {
				IDs.push(ID.clone());

				std::ops::ControlFlow::Continue(())
			},
		);

		IDs.sort();

		IDs.dedup();

		IDs
	}

	/// Purge every subscription, provider registration, command and retained
	/// handle owned by `extension_id`, disposing the handles.
	///
	/// Called by `ExtensionHost::deactivate` so a deactivated extension no
	/// longer receives events and its provider callbacks are no longer routed.
	/// Returns the number of records removed.
	pub fn RemoveExtension(&self, extension_id:&str) -> usize {
		let mut Removed = 0usize;

		let mut EventKeys:Vec<String> = Vec::new();

		let _ = self.event_subscriptions.scan::<String, ()>(.., |Event, _| {
			EventKeys.push(Event.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Event in EventKeys {
			let Subscribers =
				self.event_subscriptions.get_cloned(&Event).unwrap_or_default();

			if Subscribers.iter().any(|ID| ID == extension_id) {
				let Remaining:Vec<String> = Subscribers
					.into_iter()
					.filter(|ID| ID != extension_id)
					.collect();

				if Remaining.is_empty() {
					let _ = self.event_subscriptions.remove(&Event);
				} else {
					let _ = self.event_subscriptions.insert(Event, Remaining);
				}

				Removed += 1;
			}
		}

		let mut ProviderKeys:Vec<String> = Vec::new();

		let _ =
			self.provider_registrations.scan::<String, ()>(.., |Key, Owner| {
				if Owner.as_str() == extension_id {
					ProviderKeys.push(Key.clone());
				}

				std::ops::ControlFlow::Continue(())
			});

		for Key in ProviderKeys {
			let _ = self.provider_registrations.remove(&Key);

			Removed += 1;
		}

		let mut CommandIDs:Vec<String> = Vec::new();

		let _ =
			self.command_registrations.scan::<String, ()>(.., |ID, Owner| {
				if Owner.as_str() == extension_id {
					CommandIDs.push(ID.clone());
				}

				std::ops::ControlFlow::Continue(())
			});

		for ID in CommandIDs {
			let _ = self.command_registrations.remove(&ID);

			let _ = self.api.commands.UnregisterCommand(&ID);

			Removed += 1;
		}

		let mut TextIDs:Vec<String> = Vec::new();

		let _ = self.text_editor_command_registrations.scan::<String, ()>(
			..,
			|ID, Owner| {
				if Owner.as_str() == extension_id {
					TextIDs.push(ID.clone());
				}

				std::ops::ControlFlow::Continue(())
			},
		);

		for ID in TextIDs {
			let _ = self.text_editor_command_registrations.remove(&ID);

			let _ = self.api.commands.UnregisterCommand(&ID);

			Removed += 1;
		}

		let mut HandleKeys:Vec<String> = Vec::new();

		let _ = self.handles.scan::<String, ()>(.., |Handle, Record| {
			if Record.extension_id.as_str() == extension_id {
				HandleKeys.push(Handle.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		for Handle in HandleKeys {
			if self.DisposeHandle(&Handle) {
				Removed += 1;
			}
		}

		Removed
	}

	/// Wire or clear the live-guest event dispatcher.
	pub fn SetEventDispatcher(
		&self,

		dispatcher:Option<Arc<GuestEventDispatcher>>,
	) {
		if let Ok(mut Slot) = self.event_dispatcher.write() {
			*Slot = dispatcher;
		}
	}

	/// Extensions subscribed to one event method.
	pub async fn GetEventSubscriptions(&self, event:&str) -> Vec<String> {
		self.event_subscriptions
			.read(event, |_, Subscribers| Subscribers.clone())
			.unwrap_or_default()
	}

	/// Deliver one host event to every subscribed extension's guest.
	pub async fn EmitEvent(
		&self,

		event:&str,

		payload:&serde_json::Value,
	) -> Vec<EventDispatchResult> {
		let Subscribers = self.GetEventSubscriptions(event).await;

		if Subscribers.is_empty() {
			return Vec::new();
		}

		let Dispatcher =
			self.event_dispatcher.read().ok().and_then(|Slot| Slot.clone());

		let Some(Dispatcher) = Dispatcher else {
			dev_log!(
				"extensions",
				"warn: no event dispatcher wired; event '{}' not delivered",
				event
			);

			return Vec::new();
		};

		let mut Results = Vec::new();

		for extension_id in Subscribers {
			match Dispatcher.DispatchEvent(&extension_id, event, payload).await
			{
				Ok(result) => Results.push(result),

				Err(error) => {
					Results.push(EventDispatchResult {
						delivered:false,
						duration_ms:0,
						error:Some(error.to_string()),
						event:event.to_string(),
						extension_id,
						handler:None,
						status:None,
					});
				},
			}
		}

		Results
	}

	/// Dispatch one Mountain `$provide*`/`$prepare*`/`$resolve*`/`$release*`
	/// reverse request to the guest that registered the matching provider.
	///
	/// `method` is the ext-host protocol method name and `args` its positional
	/// argument array (or an object carrying `args` and/or `handle`). The
	/// provider registration built-in is resolved through
	/// `Provider_Registration_Of`, the provider handle is read from the first
	/// argument, and the request is forwarded through `InvokeProviderCallback`
	/// with the original method as the guest callback name.
	///
	/// Returns `Ok(None)` when the method is not a mapped provider request, the
	/// handle is missing, no registration is known for the handle, or no guest
	/// dispatcher is wired.
	pub async fn DispatchMountainProviderRequest(
		&self,

		method:&str,

		args:&serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		let Some(provider) = Provider_Registration_Of(method) else {
			return Ok(None);
		};

		let Some(handle) = Provider_Request_Handle(args) else {
			return Ok(None);
		};

		self.InvokeProviderCallback(
			provider,
			&handle,
			method,
			Provider_Request_Arguments(args),
		)
		.await
	}

	/// Route a provider callback to the extension that registered it.
	///
	/// `provider` is the registration built-in name (for example
	/// `window.registerTreeDataProvider`) and `id` the registered view/provider
	/// id. Returns `Ok(None)` when no registration or no dispatcher is known.
	pub async fn InvokeProviderCallback(
		&self,

		provider:&str,

		id:&str,

		callback:&str,

		args:serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		let Key = format!("{}:{}", provider, id);

		let Some(extension_id) = self.provider_registrations.get_cloned(&Key)
		else {
			return Ok(None);
		};

		let Dispatcher =
			self.event_dispatcher.read().ok().and_then(|Slot| Slot.clone());

		let Some(Dispatcher) = Dispatcher else {
			dev_log!(
				"extensions",
				"warn: no event dispatcher wired; provider '{}' callback '{}' \
				 not delivered",
				provider,
				callback
			);

			return Ok(None);
		};

		Dispatcher
			.CallProvider(&extension_id, provider, id, callback, args)
			.await
	}

	/// Dispatch one built-in method through the shared facade.
	async fn DispatchBuiltin(
		&self,

		extension_id:&str,

		method:&str,

		args:&[serde_json::Value],
	) -> Result<serde_json::Value> {
		if Self::IsEventMethod(method) {
			self.RecordSubscription(extension_id, method);
		} else if Self::IsProviderRegistration(method) {
			let ID = Arg_Provider_Id(args, method);

			self.RecordProviderRegistration(extension_id, method, &ID);
		}

		let API = &self.api;

		match method {
			"api.dispose" => {
				let Handles = Arg_Handles(args);

				if Handles.is_empty() {
					return Err(anyhow::anyhow!(
						"api.dispose needs a handle string, object or array"
					));
				}

				let mut Disposed = Vec::new();

				for Handle in Handles {
					if self.DisposeHandle(&Handle) {
						Disposed.push(Handle);
					}
				}

				Ok(serde_json::json!({
					"disposed": Disposed,
				}))
			},

			"env.appName" => Ok(serde_json::json!(API.env.AppName())),

			"env.appRoot" => Ok(serde_json::json!(API.env.AppRoot())),

			"env.appHost" => Ok(serde_json::json!(API.env.AppHost())),

			"env.language" => Ok(serde_json::json!(API.env.Language())),

			"env.machineId" => Ok(serde_json::json!(API.env.MachineId())),

			"env.sessionId" => Ok(serde_json::json!(API.env.SessionId())),

			"env.remoteName" => Ok(serde_json::json!(API.env.RemoteName())),

			"env.shell" => Ok(serde_json::json!(API.env.Shell())),

			"env.uiKind" => Ok(serde_json::json!(API.env.UiKind())),

			"env.uriScheme" => Ok(serde_json::json!(API.env.UriScheme())),

			"env.logLevel" => Ok(serde_json::json!(API.env.LogLevel())),

			"env.isMac" => Ok(serde_json::json!(API.env.IsMac())),

			"env.isWindows" => Ok(serde_json::json!(API.env.IsWindows())),

			"env.isLinux" => Ok(serde_json::json!(API.env.IsLinux())),

			"env.isNewAppInstall" => {
				Ok(serde_json::json!(API.env.IsNewAppInstall()))
			},

			"env.isTelemetryEnabled" => {
				Ok(serde_json::json!(API.env.IsTelemetryEnabled()))
			},

			"env.isPortable" => Ok(serde_json::json!(API.env.IsPortable())),

			"env.isWeb" => Ok(serde_json::json!(API.env.IsWeb())),

			"env.isMobile" => Ok(serde_json::json!(API.env.IsMobile())),

			"env.getEnvVar" => {
				let Name = Arg_Str(args, 0, method)?;

				Ok(serde_json::json!(API.env.GetEnvVar(Name)))
			},

			"env.createTelemetryLogger" => {
				// A telemetry logger is a real object: a stable handle, the
				// extension that owns it and the sender configuration. The
				// logger's own `logUsage`/`logError`/`dispose` methods are
				// host-routed through the returned handle.
				let Options =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let Target = format!(
					"env.createTelemetryLogger-{}",
					uuid::Uuid::new_v4()
				);

				let Disposable = Disposable::WithCallback(Box::new(|| {}));

				let Extra = serde_json::json!({
					"logError": true,
					"logUsage": true,
					"onDidChangeLogLevel": true,
					"options": Options,
					"owner": extension_id,
				});

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Target,
					Disposable,
					Extra,
				))
			},

			"env.clipboard.readText" => {
				let Text = API
					.env
					.ClipboardReadText()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Text))
			},

			"env.clipboard.writeText" => {
				let Text = Arg_Str(args, 0, method)?;

				API.env
					.ClipboardWriteText(Text)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"env.openExternal" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Opened = API
					.env
					.OpenExternal(URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Opened))
			},

			"env.asExternalUri" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Resolved = API
					.env
					.AsExternalUri(URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Resolved))
			},

			"commands.getCommands" => {
				let mut IDs = API.commands.GetCommands();

				IDs.extend(self.GetBridgeCommands());

				IDs.sort();

				IDs.dedup();

				Ok(serde_json::json!(IDs))
			},

			"commands.registerCommand" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = self
					.command_registrations
					.insert(ID.clone(), extension_id.to_string());

				let _ = API
					.commands
					.RegisterHostCommand(ID.clone())
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable::new(),
					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"commands.registerTextEditorCommand" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = self
					.text_editor_command_registrations
					.insert(ID.clone(), extension_id.to_string());

				let _ = API
					.commands
					.RegisterHostTextEditorCommand(ID.clone())
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable::new(),
					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"commands.executeCommand" => {
				let ID = Arg_Str(args, 0, method)?;

				let CommandArgs = if args.len() > 1 {
					args[1..].to_vec()
				} else {
					Vec::new()
				};

				let Provider = if self.command_registrations.contains_key(&ID) {
					Some("commands.registerCommand")
				} else if self
					.text_editor_command_registrations
					.contains_key(&ID)
				{
					Some("commands.registerTextEditorCommand")
				} else {
					None
				};

				if let Some(Provider) = Provider {
					if let Some(Value) = self
						.InvokeProviderCallback(
							Provider,
							&ID,
							"execute",
							serde_json::json!(CommandArgs.clone()),
						)
						.await?
					{
						return Ok(Value);
					}
				}

				let Result:serde_json::Value = API
					.commands
					.ExecuteCommand(ID, CommandArgs)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(Result)
			},

			"extensions.all" => Ok(serde_json::json!(API.extensions.all())),

			"extensions.getExtension" => {
				let ID = Arg_Str(args, 0, method)?;

				Ok(serde_json::json!(API.extensions.GetExtension(ID)))
			},

			"extensions.onDidChange" => {
				let Disposable = API.extensions.OnDidChange();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.workspaceFolders" => {
				Ok(serde_json::json!(API.workspace.WorkspaceFolders()))
			},

			"workspace.asRelativePath" => {
				let Path = Arg_Str(args, 0, method)?;

				Ok(serde_json::json!(API.workspace.AsRelativePath(&Path)))
			},

			"workspace.getConfiguration" => {
				let Section = args
					.first()
					.and_then(serde_json::Value::as_str)
					.map(String::from);

				Ok(API.workspace.GetConfiguration(Section).Snapshot())
			},

			"workspace.encode" => {
				let Content = Arg_Str(args, 0, method)?;

				let Options = args.get(1).cloned();

				let Bytes = API
					.workspace
					.Encode(&Content, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Bytes))
			},

			"workspace.decode" => {
				let Content = Arg_Bytes(args, 0, method)?;

				let Options = args.get(1).cloned();

				let Text = API
					.workspace
					.Decode(&Content, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Text))
			},

			"workspace.fs.readFile" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Bytes = API
					.workspace
					.fs
					.ReadFile(&URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Bytes))
			},

			"workspace.fs.writeFile" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Content = Arg_Bytes(args, 1, method)?;

				API.workspace
					.fs
					.WriteFile(&URI, &Content)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.fs.stat" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Stat = API
					.workspace
					.fs
					.Stat(&URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Stat))
			},

			"workspace.fs.readDirectory" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Entries = API
					.workspace
					.fs
					.ReadDirectory(&URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Entries))
			},

			"workspace.fs.createDirectory" => {
				let URI = Arg_Uri(args, 0, method)?;

				API.workspace
					.fs
					.CreateDirectory(&URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.fs.delete" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Options = args.get(1).cloned();

				API.workspace
					.fs
					.Delete(&URI, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.fs.rename" => {
				let Source = Arg_Uri(args, 0, method)?;

				let Target = Arg_Uri(args, 1, method)?;

				let Options = args.get(2).cloned();

				API.workspace
					.fs
					.Rename(&Source, &Target, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.fs.copy" => {
				let Source = Arg_Uri(args, 0, method)?;

				let Target = Arg_Uri(args, 1, method)?;

				let Options = args.get(2).cloned();

				API.workspace
					.fs
					.Copy(&Source, &Target, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.findFiles" => {
				let Include = Arg_Stringish(args, 0);

				let Exclude = Arg_Stringish(args, 1);

				let Files = API
					.workspace
					.FindFiles(Include, Exclude)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Files))
			},

			"workspace.openTextDocument" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Document = API
					.workspace
					.OpenTextDocument(URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Document))
			},

			"workspace.applyEdit" => {
				let Edit =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let Result = API
					.workspace
					.ApplyEdit(Edit)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(Result)
			},

			"workspace.getWorkspaceFolder" => {
				let URI = Arg_Uri(args, 0, method)?;

				Ok(serde_json::json!(API.workspace.GetWorkspaceFolder(&URI)))
			},

			"workspace.name" => Ok(serde_json::json!(API.workspace.Name())),

			"workspace.rootPath" => {
				Ok(serde_json::json!(API.workspace.RootPath()))
			},

			"workspace.workspaceFile" => {
				Ok(serde_json::json!(API.workspace.WorkspaceFile()))
			},

			"workspace.isTrusted" => {
				Ok(serde_json::json!(API.workspace.IsTrusted()))
			},

			"workspace.textDocuments" => {
				Ok(serde_json::json!(API.workspace.TextDocuments()))
			},

			"workspace.save" => {
				let URI = args
					.first()
					.and_then(serde_json::Value::as_str)
					.map(String::from);

				API.workspace
					.Save(URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.saveAll" => {
				let IncludeUntitled = args
					.first()
					.and_then(serde_json::Value::as_bool)
					.unwrap_or(false);

				API.workspace
					.SaveAll(IncludeUntitled)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.saveAs" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Path = API
					.workspace
					.SaveAs(URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Path))
			},

			"workspace.openNotebookDocument" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Document = API
					.workspace
					.OpenNotebookDocument(URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Document))
			},

			"workspace.updateWorkspaceFolders" => {
				let Start = args
					.first()
					.and_then(serde_json::Value::as_u64)
					.map(|Value| Value as u32);

				let DeleteCount = args
					.get(1)
					.and_then(serde_json::Value::as_u64)
					.map(|Value| Value as u32);

				let Added = args
					.get(2)
					.and_then(serde_json::Value::as_array)
					.map(|Items| {
						Items
							.iter()
							.filter_map(|Item| {
								serde_json::from_value::<WorkspaceFolder>(
									Item.clone(),
								)
								.ok()
							})
							.collect::<Vec<WorkspaceFolder>>()
					});

				let Result = API
					.workspace
					.UpdateWorkspaceFolders(Start, DeleteCount, Added)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Result))
			},

			"workspace.registerTextDocumentContentProvider" => {
				let Scheme = Arg_Str(args, 0, method)?;

				let Disposable =
					API.workspace.RegisterTextDocumentContentProvider(&Scheme);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Scheme,
					Disposable,
					serde_json::json!({ "scheme": Scheme.clone() }),
				))
			},

			"workspace.registerFileSystemProvider" => {
				let Scheme = Arg_Str(args, 0, method)?;

				let Disposable =
					API.workspace.RegisterFileSystemProvider(&Scheme);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Scheme,
					Disposable,
					serde_json::json!({ "scheme": Scheme.clone() }),
				))
			},

			"workspace.registerNotebookSerializer" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.workspace.RegisterNotebookSerializer(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"workspace.registerTaskProvider" => {
				let Type = Arg_Str(args, 0, method)?;

				let Disposable = API.workspace.RegisterTaskProvider(&Type);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Type,
					Disposable,
					serde_json::json!({ "type": Type.clone() }),
				))
			},

			"workspace.registerTimelineProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.workspace.RegisterTimelineProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"workspace.registerWorkspaceTimelineProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable =
					API.workspace.RegisterWorkspaceTimelineProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"workspace.createFileSystemWatcher" => {
				let Glob = Arg_Str(args, 0, method)?;

				let Disposable = API.workspace.CreateFileSystemWatcher(&Glob);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Glob,
					Disposable,
					serde_json::json!({ "glob": Glob.clone() }),
				))
			},

			"workspace.onDidChangeTextDocument" => {
				let Disposable = API.workspace.OnDidChangeTextDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidOpenTextDocument" => {
				let Disposable = API.workspace.OnDidOpenTextDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidCloseTextDocument" => {
				let Disposable = API.workspace.OnDidCloseTextDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidSaveTextDocument" => {
				let Disposable = API.workspace.OnDidSaveTextDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onWillSaveTextDocument" => {
				let Disposable = API.workspace.OnWillSaveTextDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidChangeConfiguration" => {
				let Disposable = API.workspace.OnDidChangeConfiguration();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidChangeWorkspaceFolders" => {
				let Disposable = API.workspace.OnDidChangeWorkspaceFolders();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidCreateFiles" => {
				let Disposable = API.workspace.OnDidCreateFiles();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidDeleteFiles" => {
				let Disposable = API.workspace.OnDidDeleteFiles();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidRenameFiles" => {
				let Disposable = API.workspace.OnDidRenameFiles();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onWillCreateFiles" => {
				let Disposable = API.workspace.OnWillCreateFiles();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onWillDeleteFiles" => {
				let Disposable = API.workspace.OnWillDeleteFiles();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onWillRenameFiles" => {
				let Disposable = API.workspace.OnWillRenameFiles();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidGrantWorkspaceTrust" => {
				let Disposable = API.workspace.OnDidGrantWorkspaceTrust();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidChangeNotebookDocument" => {
				let Disposable = API.workspace.OnDidChangeNotebookDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidOpenNotebookDocument" => {
				let Disposable = API.workspace.OnDidOpenNotebookDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidCloseNotebookDocument" => {
				let Disposable = API.workspace.OnDidCloseNotebookDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidSaveNotebookDocument" => {
				let Disposable = API.workspace.OnDidSaveNotebookDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onWillSaveNotebookDocument" => {
				let Disposable = API.workspace.OnWillSaveNotebookDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.showInformationMessage" => {
				let Message = Arg_Str_Or(args, 0, "");

				let Items = if args.len() > 1 {
					Some(serde_json::json!(args[1..].to_vec()))
				} else {
					None
				};

				let ID = API
					.window
					.ShowMessage("info", &Message, Items)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(ID))
			},

			"window.showWarningMessage" => {
				let Message = Arg_Str_Or(args, 0, "");

				let Items = if args.len() > 1 {
					Some(serde_json::json!(args[1..].to_vec()))
				} else {
					None
				};

				let ID = API
					.window
					.ShowMessage("warning", &Message, Items)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(ID))
			},

			"window.showErrorMessage" => {
				let Message = Arg_Str_Or(args, 0, "");

				let Items = if args.len() > 1 {
					Some(serde_json::json!(args[1..].to_vec()))
				} else {
					None
				};

				let ID = API
					.window
					.ShowMessage("error", &Message, Items)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(ID))
			},

			"window.showQuickPick" => {
				let Items = Arg_Items(args, 0);

				let Options = args.get(1).cloned();

				let Selection = API
					.window
					.ShowQuickPickItems(Items, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Selection))
			},

			"window.showInputBox" => {
				let (Prompt, Options) = match args.first() {
					Some(serde_json::Value::Object(Object)) => {
						let Prompt = Object
							.get("prompt")
							.and_then(serde_json::Value::as_str)
							.unwrap_or("")
							.to_string();

						let mut Options = Object.clone();

						let _ = Options.remove("prompt");

						(Prompt, Some(serde_json::Value::Object(Options)))
					},

					_ => (Arg_Str_Or(args, 0, ""), args.get(1).cloned()),
				};

				let Value = API
					.window
					.ShowInputBoxWithOptions(Prompt, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Value))
			},

			"window.showOpenDialog" => {
				let Options = Unwrap_Options(args);

				let Paths = API
					.window
					.ShowOpenDialog(Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Paths))
			},

			"window.showSaveDialog" => {
				let Options = Unwrap_Options(args);

				let Path = API
					.window
					.ShowSaveDialog(Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Path))
			},

			"window.showWorkspaceFolderPick" => {
				let Options =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let Folder = API
					.window
					.ShowWorkspaceFolderPick(Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				if Folder.is_some() {
					Ok(serde_json::json!(Folder))
				} else {
					let Folder =
						API.workspace.WorkspaceFolders().into_iter().next();

					Ok(serde_json::json!(Folder))
				}
			},

			"window.showTextDocument" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Options = args.get(1).cloned();

				let Editor = API
					.window
					.ShowTextDocumentWithOptions(URI, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Editor))
			},

			"window.showNotebookDocument" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Editor = API
					.window
					.ShowNotebookDocument(URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Editor))
			},

			"window.createOutputChannel" => {
				let Name = Arg_Str(args, 0, method)?;

				let Channel = API.window.CreateOutputChannel(Name.clone());

				let ChannelForDispose = Channel.clone();

				let Disposable =
					Disposable::WithCallback(Box::new(move || {
						ChannelForDispose.dispose();
					}));

				let Extra = serde_json::json!({ "name": Name.clone() });

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Name,
					Disposable,
					Extra,
				))
			},

			"window.createTerminal" => {
				let Name = Arg_Str_Or(args, 0, "terminal");

				let Shell = Arg_Str_Or(args, 1, "");

				let Disposable = API.terminal.CreateTerminal(&Name, &Shell);

				let TerminalInfo = API
					.terminal
					.LocalTerminals()
					.into_iter()
					.last()
					.unwrap_or_else(|| serde_json::json!({}));

				let Extra = serde_json::json!({
					"name": Name.clone(),
					"shell": Shell,
					"terminalHandle": TerminalInfo
						.get("handle")
						.cloned()
						.unwrap_or(serde_json::Value::Null),
				});

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Name,
					Disposable,
					Extra,
				))
			},

			"window.createWebviewPanel" => {
				let ID = Arg_Str(args, 0, method)?;

				let Title = Arg_Str_Or(args, 1, "");

				let Disposable = API.window.CreateWebviewPanel(&ID, &Title);

				let Extra = serde_json::json!({
					"id": ID.clone(),
					"title": Title,
				});

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					Extra,
				))
			},

			"window.createStatusBarItem" => {
				let Alignment = args
					.first()
					.and_then(serde_json::Value::as_str)
					.map(String::from);

				let Priority = args.get(1).and_then(serde_json::Value::as_f64);

				let Item = API
					.window
					.CreateStatusBarItem(Alignment, Priority)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				let ID = Item
					.get("id")
					.and_then(serde_json::Value::as_str)
					.unwrap_or("status-bar-item")
					.to_string();

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable::new(),
					Item,
				))
			},

			"window.setStatusBarMessage" => {
				let Text = Arg_Str(args, 0, method)?;

				let Timeout = args.get(1).and_then(serde_json::Value::as_u64);

				let Disposable = API.window.SetStatusBarMessage(&Text, Timeout);

				let Target = format!("status-{}", uuid::Uuid::new_v4());

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Target,
					Disposable,
					serde_json::json!({ "text": Text }),
				))
			},

			"window.withProgress" => {
				let Options =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let OptionsForCallback = Options.clone();

				let Reply = API
					.window
					.WithProgressAsync(Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				let ID = Reply
					.get("id")
					.and_then(serde_json::Value::as_str)
					.unwrap_or("progress")
					.to_string();

				let Callback = args
					.get(1)
					.and_then(serde_json::Value::as_str)
					.map(String::from)
					.or_else(|| {
						OptionsForCallback
							.get("callbackId")
							.and_then(serde_json::Value::as_str)
							.map(String::from)
					});

				if let Some(Callback) = Callback {
					let _ = self
						.Invoke_Guest(
							extension_id,
							&serde_json::json!({
								"args": {
									"options": OptionsForCallback.clone(),
									"progressId": ID.clone(),
								},
								"callback": Callback,
								"id": ID.clone(),
								"kind": "progress",
								"options": OptionsForCallback,
								"progressId": ID.clone(),
							}),
						)
						.await;
				}

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable::new(),
					Reply,
				))
			},

			"window.progress.report" => {
				let ID = Arg_Str(args, 0, method)?;

				let Target = self.Resolve_Handle_Id(&ID);

				let Increment = args.get(1).and_then(serde_json::Value::as_f64);

				let Message = args
					.get(2)
					.and_then(serde_json::Value::as_str)
					.map(String::from);

				API.window
					.ReportProgress(&Target, Increment, Message)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!({ "id": Target }))
			},

			"window.progress.end" => {
				let ID = Arg_Str(args, 0, method)?;

				let Target = self.Resolve_Handle_Id(&ID);

				API.window
					.EndProgress(&Target)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				let Handle = if self.handles.contains_key(&ID) {
					ID.clone()
				} else {
					self.Find_Handle("window.withProgress", &ID)
						.unwrap_or_else(|| ID.clone())
				};

				let Disposed = self.DisposeHandle(&Handle);

				Ok(serde_json::json!({
					"disposed": Disposed,
					"id": Target,
				}))
			},

			"window.outputChannel.append"
			| "window.outputChannel.appendLine" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Text = Arg_Str(args, 1, method)?;

				let Some((Kind, Name, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown output channel handle {}",
						method,
						Handle
					));
				};

				if Kind != "window.createOutputChannel" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not an output channel",
						method,
						Handle,
						Kind
					));
				}

				let Channel = API.window.CreateOutputChannel(Name);

				if method == "window.outputChannel.appendLine" {
					Channel.AppendLine(&Text);
				} else {
					Channel.append(&Text);
				}

				Ok(serde_json::json!({
					"appended": true,
					"handle": Handle,
				}))
			},

			"window.outputChannel.show"
			| "window.outputChannel.hide"
			| "window.outputChannel.clear" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Some((Kind, Name, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown output channel handle {}",
						method,
						Handle
					));
				};

				if Kind != "window.createOutputChannel" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not an output channel",
						method,
						Handle,
						Kind
					));
				}

				let Channel = API.window.CreateOutputChannel(Name);

				match method {
					"window.outputChannel.show" => Channel.show(),

					"window.outputChannel.hide" => Channel.hide(),

					_ => Channel.clear(),
				}

				Ok(serde_json::json!({
					"handle": Handle,
					"updated": true,
				}))
			},

			"window.outputChannel.dispose"
			| "window.terminal.dispose"
			| "window.webviewPanel.dispose"
			| "window.treeView.dispose"
			| "window.quickPick.dispose"
			| "window.inputBox.dispose"
			| "window.statusBarItem.dispose"
			| "languages.diagnosticCollection.dispose"
			| "env.telemetryLogger.dispose" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Disposed = self.DisposeHandle(&Handle);

				Ok(serde_json::json!({
					"disposed": Disposed,
					"handle": Handle,
				}))
			},

			"window.terminal.sendText" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Text = Arg_Str(args, 1, method)?;

				let Some((Kind, _, _, Data)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown terminal handle {}",
						method,
						Handle
					));
				};

				if Kind != "window.createTerminal" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a terminal",
						method,
						Handle,
						Kind
					));
				}

				let TerminalID = Data
					.get("terminalHandle")
					.and_then(serde_json::Value::as_u64)
					.unwrap_or(0) as u32;

				API.terminal
					.SendText(TerminalID, &Text)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				let TextForState = Text.clone();

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"lastText".to_string(),
							serde_json::json!(TextForState),
						);
					}
				});

				Ok(serde_json::json!({
					"handle": Handle,
					"sent": true,
				}))
			},

			"window.terminal.show" | "window.terminal.hide" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Some((Kind, _, _, Data)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown terminal handle {}",
						method,
						Handle
					));
				};

				if Kind != "window.createTerminal" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a terminal",
						method,
						Handle,
						Kind
					));
				}

				let TerminalID = Data
					.get("terminalHandle")
					.and_then(serde_json::Value::as_u64)
					.unwrap_or(0) as u32;

				let Visible = method == "window.terminal.show";

				if Visible {
					let PreserveFocus = args
						.get(1)
						.and_then(serde_json::Value::as_bool)
						.unwrap_or(false);

					API.terminal
						.Show(TerminalID, PreserveFocus)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?;
				} else {
					API.terminal
						.Hide(TerminalID)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?;
				}

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),
							serde_json::json!(Visible),
						);
					}
				});

				Ok(serde_json::json!({
					"handle": Handle,
					"visible": Visible,
				}))
			},

			"window.webviewPanel.postMessage" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Message =
					args.get(1).cloned().unwrap_or(serde_json::Value::Null);

				let Some((Kind, ViewID, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown webview panel handle {}",
						method,
						Handle
					));
				};

				if Kind != "window.createWebviewPanel" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a webview panel",
						method,
						Handle,
						Kind
					));
				}

				let _ = self.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let mut Messages = Object
							.get("messages")
							.and_then(serde_json::Value::as_array)
							.cloned()
							.unwrap_or_default();

						Messages.push(Message);

						let _ = Object.insert(
							"messages".to_string(),
							serde_json::json!(Messages),
						);
					}
				});

				Ok(serde_json::json!({
					"handle": Handle,
					"posted": true,
					"viewType": ViewID,
				}))
			},

			"window.webviewPanel.reveal" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Some((Kind, ViewID, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown webview panel handle {}",
						method,
						Handle
					));
				};

				if Kind != "window.createWebviewPanel" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a webview panel",
						method,
						Handle,
						Kind
					));
				}

				let _ = self.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"revealed".to_string(),
							serde_json::json!(true),
						);
					}
				});

				Ok(serde_json::json!({
					"handle": Handle,
					"revealed": true,
					"viewType": ViewID,
				}))
			},

			"window.treeView.reveal" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Element =
					args.get(1).cloned().unwrap_or(serde_json::Value::Null);

				let Some((Kind, ViewID, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown tree view handle {}",
						method,
						Handle
					));
				};

				if Kind != "window.createTreeView" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a tree view",
						method,
						Handle,
						Kind
					));
				}

				let _ = self.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"revealed".to_string(),
							serde_json::json!(true),
						);

						let _ = Object.insert(
							"selection".to_string(),
							serde_json::json!([Element]),
						);
					}
				});

				Ok(serde_json::json!({
					"handle": Handle,
					"revealed": true,
					"viewId": ViewID,
				}))
			},

			"window.quickPick.setItems" | "window.quickPick.setActiveItems" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Items = Arg_Items(args, 1);

				let Some((Kind, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown quick pick handle {}",
						method,
						Handle
					));
				};

				if Kind != "window.createQuickPick" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a quick pick",
						method,
						Handle,
						Kind
					));
				}

				let Key = if method == "window.quickPick.setItems" {
					"items"
				} else {
					"activeItems"
				};

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object
							.insert(Key.to_string(), serde_json::json!(Items));
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"window.quickPick.show" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Some((Kind, _, _, Data)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown quick pick handle {}",
						method,
						Handle
					));
				};

				if Kind != "window.createQuickPick" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a quick pick",
						method,
						Handle,
						Kind
					));
				}

				let State = self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({}));

				let Items = State
					.get("items")
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default();

				let Options = Data.get("options").cloned();

				let mut Selected = None;

				if !Items.is_empty() {
					Selected = API
						.window
						.ShowQuickPickItems(Items, Options)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?;
				}

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),
							serde_json::json!(true),
						);

						if let Some(Selected) = Selected {
							let _ = Object.insert(
								"selectedItems".to_string(),
								serde_json::json!([Selected]),
							);
						}
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"window.quickPick.hide" => {
				let Handle = Arg_Str(args, 0, method)?;

				let _ = self.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),
							serde_json::json!(false),
						);
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"window.quickPick.accept" => {
				let Handle = Arg_Str(args, 0, method)?;

				let State = self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({}));

				let Accepted = State
					.get("selectedItems")
					.or_else(|| State.get("activeItems"))
					.cloned()
					.unwrap_or(serde_json::Value::Null);

				let _ = self.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),
							serde_json::json!(false),
						);
					}
				});

				Ok(serde_json::json!({
					"accepted": Accepted,
					"handle": Handle,
				}))
			},

			"window.inputBox.setValue" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Value = Arg_Str(args, 1, method)?;

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"value".to_string(),
							serde_json::json!(Value),
						);
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"window.inputBox.show" => {
				let Handle = Arg_Str(args, 0, method)?;

				let State = self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({}));

				let Prompt = State
					.get("prompt")
					.and_then(serde_json::Value::as_str)
					.unwrap_or("")
					.to_string();

				let Options = State.get("options").cloned();

				let Value = API
					.window
					.ShowInputBoxWithOptions(Prompt, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),
							serde_json::json!(true),
						);

						if let Some(Value) = Value {
							let _ = Object.insert(
								"value".to_string(),
								serde_json::json!(Value),
							);
						}
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"window.inputBox.hide" => {
				let Handle = Arg_Str(args, 0, method)?;

				let _ = self.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),
							serde_json::json!(false),
						);
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"window.inputBox.accept" => {
				let Handle = Arg_Str(args, 0, method)?;

				let State = self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({}));

				let Value = State
					.get("value")
					.cloned()
					.unwrap_or(serde_json::Value::Null);

				let _ = self.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),
							serde_json::json!(false),
						);
					}
				});

				Ok(serde_json::json!({
					"handle": Handle,
					"value": Value,
				}))
			},

			"window.statusBarItem.setText" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Text = Arg_Str(args, 1, method)?;

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"text".to_string(),
							serde_json::json!(Text),
						);
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"window.statusBarItem.show" | "window.statusBarItem.hide" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Visible = method == "window.statusBarItem.show";

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),
							serde_json::json!(Visible),
						);
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"languages.diagnosticCollection.set" => {
				let Handle = Arg_Str(args, 0, method)?;

				let URI = Arg_Uri(args, 1, method)?;

				let Diagnostics = Arg_Array(args, 2);

				let Some((Kind, Name, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown diagnostic collection handle {}",
						method,
						Handle
					));
				};

				if Kind != "languages.createDiagnosticCollection" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a diagnostic collection",
						method,
						Handle,
						Kind
					));
				}

				let Collection =
					API.languages.CreateDiagnosticCollection(Some(Name));

				Collection.SetRaw(URI, Diagnostics);

				Ok(serde_json::json!({ "handle": Handle, "updated": true }))
			},

			"languages.diagnosticCollection.delete" => {
				let Handle = Arg_Str(args, 0, method)?;

				let URI = Arg_Uri(args, 1, method)?;

				let Some((Kind, Name, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown diagnostic collection handle {}",
						method,
						Handle
					));
				};

				if Kind != "languages.createDiagnosticCollection" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a diagnostic collection",
						method,
						Handle,
						Kind
					));
				}

				let Collection =
					API.languages.CreateDiagnosticCollection(Some(Name));

				Collection.delete(URI);

				Ok(serde_json::json!({ "handle": Handle, "updated": true }))
			},

			"languages.diagnosticCollection.clear" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Some((Kind, Name, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown diagnostic collection handle {}",
						method,
						Handle
					));
				};

				if Kind != "languages.createDiagnosticCollection" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a diagnostic collection",
						method,
						Handle,
						Kind
					));
				}

				let Collection =
					API.languages.CreateDiagnosticCollection(Some(Name));

				Collection.clear();

				Ok(serde_json::json!({ "handle": Handle, "updated": true }))
			},

			"env.telemetryLogger.logUsage" | "env.telemetryLogger.logError" => {
				let Handle = Arg_Str(args, 0, method)?;

				let EventName = Arg_Str(args, 1, method)?;

				let Data =
					args.get(2).cloned().unwrap_or(serde_json::Value::Null);

				let Kind = if method.ends_with("logError") {
					"error"
				} else {
					"usage"
				};

				if let Ok(mut Events) = self.telemetry_events.lock() {
					Events.push(serde_json::json!({
						"data": Data,
						"eventName": EventName,
						"handle": Handle,
						"kind": Kind,
						"timestamp": std::time::SystemTime::now()
							.duration_since(std::time::UNIX_EPOCH)
							.map(|Duration| Duration.as_millis() as u64)
							.unwrap_or(0),
					}));
				}

				Ok(serde_json::json!({
					"handle": Handle,
					"recorded": true,
				}))
			},

			"env.telemetryLogger.entries" => {
				let Events = self
					.telemetry_events
					.lock()
					.map(|Events| (*Events).clone())
					.unwrap_or_default();

				Ok(serde_json::json!(Events))
			},

			"env.telemetryLogger.onDidChangeLogLevel" => {
				Ok(self.Event_Handle(
					extension_id,
					method,
					args,
					Disposable::new(),
				))
			},

			"window.activeTextEditor" => {
				let Editor = API
					.window
					.ActiveTextEditorAsync()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Editor))
			},

			"window.visibleTextEditors" => {
				let Editors = API
					.window
					.VisibleTextEditorsAsync()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Editors))
			},

			"window.state" => {
				let State = API
					.window
					.StateAsync()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(State)
			},

			"window.activeColorTheme" => {
				let Theme = API
					.window
					.ActiveColorThemeAsync()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(Theme)
			},

			"window.activeTerminal" => {
				let Terminal = API
					.terminal
					.ActiveTerminal()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Terminal))
			},

			"window.terminals" => {
				let Terminals = API
					.terminal
					.Terminals()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Terminals))
			},

			"window.registerWebviewViewProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.window.RegisterWebviewViewProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "viewId": ID.clone() }),
				))
			},

			"window.registerWebviewPanelSerializer" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.window.RegisterWebviewPanelSerializer(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "viewType": ID.clone() }),
				))
			},

			"window.registerUriHandler" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.window.RegisterUriHandler(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({}),
				))
			},

			"window.registerTreeDataProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.window.RegisterTreeDataProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "viewId": ID.clone() }),
				))
			},

			"window.createTreeView" => {
				let ID = Arg_Str(args, 0, method)?;

				let Options =
					args.get(1).cloned().unwrap_or(serde_json::Value::Null);

				let Disposable =
					API.window.CreateTreeViewWithOptions(&ID, Options.clone());

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({
						"options": Options,
						"viewId": ID.clone(),
					}),
				))
			},

			"window.registerCustomEditorProvider" => {
				let ViewType = Arg_Str(args, 0, method)?;

				let Options = args
					.get(2)
					.or_else(|| args.get(1))
					.cloned()
					.unwrap_or(serde_json::Value::Null);

				let Disposable =
					API.window.RegisterCustomEditorProviderWithOptions(
						&ViewType,
						Options.clone(),
					);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ViewType,
					Disposable,
					serde_json::json!({
						"options": Options,
						"viewType": ViewType.clone(),
					}),
				))
			},

			"window.registerFileDecorationProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.window.RegisterFileDecorationProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({}),
				))
			},

			"window.createTextEditorDecorationType" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.window.CreateTextEditorDecorationType(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({}),
				))
			},

			"window.createQuickPick" => {
				let Disposable = API.window.CreateQuickPick();

				let ID = format!("quickPick-{}", uuid::Uuid::new_v4());

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "kind": "quickPick" }),
				))
			},

			"window.createInputBox" => {
				let Disposable = API.window.CreateInputBox();

				let ID = format!("inputBox-{}", uuid::Uuid::new_v4());

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "kind": "inputBox" }),
				))
			},

			"window.registerTerminalProfileProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable =
					API.terminal.RegisterTerminalProfileProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({}),
				))
			},

			"window.registerTerminalLinkProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.terminal.RegisterTerminalLinkProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({}),
				))
			},

			"window.onDidChangeActiveTextEditor" => {
				let Disposable = API.window.OnDidChangeActiveTextEditor();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeVisibleTextEditors" => {
				let Disposable = API.window.OnDidChangeVisibleTextEditors();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeTextEditorSelection" => {
				let Disposable = API.window.OnDidChangeTextEditorSelection();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeActiveColorTheme" => {
				let Disposable = API.window.OnDidChangeActiveColorTheme();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidOpenTerminal" => {
				let Disposable = API.window.OnDidOpenTerminal();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidCloseTerminal" => {
				let Disposable = API.window.OnDidCloseTerminal();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeActiveTerminal" => {
				let Disposable = API.window.OnDidChangeActiveTerminal();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeTerminalState" => {
				let Disposable = API.window.OnDidChangeTerminalState();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeTerminalShellIntegration" => {
				let Disposable =
					API.window.OnDidChangeTerminalShellIntegration();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidStartTerminalShellExecution" => {
				let Disposable = API.window.OnDidStartTerminalShellExecution();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidEndTerminalShellExecution" => {
				let Disposable = API.window.OnDidEndTerminalShellExecution();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeTextEditorVisibleRanges" => {
				let Disposable =
					API.window.OnDidChangeTextEditorVisibleRanges();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeTextEditorOptions" => {
				let Disposable = API.window.OnDidChangeTextEditorOptions();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeTextEditorViewColumn" => {
				let Disposable = API.window.OnDidChangeTextEditorViewColumn();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeWindowState" => {
				let Disposable = API.window.OnDidChangeWindowState();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeActiveNotebookEditor" => {
				let Disposable = API.window.OnDidChangeActiveNotebookEditor();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeVisibleNotebookEditors" => {
				let Disposable = API.window.OnDidChangeVisibleNotebookEditors();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeNotebookEditorSelection" => {
				let Disposable =
					API.window.OnDidChangeNotebookEditorSelection();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeNotebookEditorVisibleRanges" => {
				let Disposable =
					API.window.OnDidChangeNotebookEditorVisibleRanges();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"languages.getLanguages" => {
				let Languages = API.languages.GetLanguagesAsync().await;

				Ok(serde_json::json!(Languages))
			},

			"languages.match" => {
				let Selector = Arg_Selector(args, 0);

				let (Uri, Language) = Arg_Document(args, 1);

				Ok(serde_json::json!(
					API.languages.Match(&Selector, &Uri, &Language)
				))
			},

			"languages.createDiagnosticCollection" => {
				let Name = args
					.first()
					.and_then(serde_json::Value::as_str)
					.map(String::from);

				let Collection =
					API.languages.CreateDiagnosticCollection(Name.clone());

				let CollectionForDispose = Collection.clone();

				let Disposable =
					Disposable::WithCallback(Box::new(move || {
						CollectionForDispose.dispose();
					}));

				let Target = Name.clone().unwrap_or_else(|| {
					format!("diagnostics-{}", uuid::Uuid::new_v4())
				});

				let Extra = serde_json::json!({ "name": Name });

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Target,
					Disposable,
					Extra,
				))
			},

			"languages.setLanguageConfiguration" => {
				let Language = Arg_Str(args, 0, method)?;

				let Disposable =
					API.languages.SetLanguageConfiguration(Language.clone());

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Language,
					Disposable,
					serde_json::json!({ "language": Language.clone() }),
				))
			},

			"languages.setTextDocumentLanguage" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Language = Arg_Str(args, 1, method)?;

				API.languages
					.SetTextDocumentLanguage(&URI, &Language)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"languages.createLanguageStatusItem" => {
				let ID = Arg_Str(args, 0, method)?;

				let Selector = Arg_Selector(args, 1);

				let Disposable =
					API.languages.CreateLanguageStatusItem(&ID, &Selector);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({}),
				))
			},

			"languages.onDidChangeDiagnostics" => {
				let Disposable = API.languages.OnDidChangeDiagnostics();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerCompletionItemProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Triggers = Arg_Strings(args, 2);

				let Disposable = API
					.languages
					.RegisterCompletionItemProvider(
						Selector,
						EmptyCompletionProvider,
						Some(Triggers),
					)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerHoverProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API.languages.RegisterHoverProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDefinitionProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterDefinitionProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerReferenceProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterReferenceProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerCodeActionsProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterCodeActionsProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentHighlightProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterDocumentHighlightProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentSymbolProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterDocumentSymbolProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerWorkspaceSymbolProvider" => {
				let Disposable =
					API.languages.RegisterWorkspaceSymbolProvider();

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerRenameProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API.languages.RegisterRenameProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentFormattingEditProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterDocumentFormattingEditProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentRangeFormattingEditProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterDocumentRangeFormattingEditProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerOnTypeFormattingEditProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterOnTypeFormattingEditProvider(Selector, Vec::new());

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerSignatureHelpProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterSignatureHelpProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerCodeLensProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterCodeLensProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerFoldingRangeProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterFoldingRangeProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerSelectionRangeProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterSelectionRangeProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentSemanticTokensProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterDocumentSemanticTokensProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentRangeSemanticTokensProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterDocumentRangeSemanticTokensProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerInlayHintsProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterInlayHintsProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerTypeHierarchyProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterTypeHierarchyProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerCallHierarchyProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterCallHierarchyProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerLinkedEditingRangeProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterLinkedEditingRangeProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDeclarationProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterDeclarationProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerImplementationProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterImplementationProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerTypeDefinitionProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterTypeDefinitionProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentLinkProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterDocumentLinkProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerColorProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API.languages.RegisterColorProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentDropEditProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterDocumentDropEditProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentPasteEditProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterDocumentPasteEditProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerEvaluatableExpressionProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterEvaluatableExpressionProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerInlineValuesProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterInlineValuesProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerInlineCompletionItemProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterInlineCompletionItemProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerMultiDocumentHighlightProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterMultiDocumentHighlightProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerNewSymbolNamesProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterNewSymbolNamesProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerStructuralDiffProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterStructuralDiffProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"tasks.registerTaskProvider" => {
				let Type = Arg_Str(args, 0, method)?;

				let Disposable = API.tasks.RegisterTaskProvider(&Type);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Type,
					Disposable,
					serde_json::json!({ "type": Type.clone() }),
				))
			},

			"tasks.executeTask" => {
				let Task =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				API.tasks
					.ExecuteTask(Task)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"tasks.fetchTasks" => {
				let Filter = args.first().cloned();

				let Tasks = API
					.tasks
					.FetchTasks(Filter)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Tasks))
			},

			"tasks.taskExecutions" => {
				let Executions = API
					.tasks
					.TaskExecutions()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Executions))
			},

			"tasks.onDidStartTask" => {
				let Disposable = API.tasks.OnDidStartTask();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"tasks.onDidEndTask" => {
				let Disposable = API.tasks.OnDidEndTask();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"tasks.onDidStartTaskProcess" => {
				let Disposable = API.tasks.OnDidStartTaskProcess();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"tasks.onDidEndTaskProcess" => {
				let Disposable = API.tasks.OnDidEndTaskProcess();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"debug.registerDebugConfigurationProvider" => {
				let Type = Arg_Str(args, 0, method)?;

				let Disposable =
					API.debug.RegisterDebugConfigurationProvider(&Type);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Type,
					Disposable,
					serde_json::json!({ "type": Type.clone() }),
				))
			},

			"debug.registerDebugAdapterDescriptorFactory" => {
				let Type = Arg_Str(args, 0, method)?;

				let Disposable =
					API.debug.RegisterDebugAdapterDescriptorFactory(&Type);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Type,
					Disposable,
					serde_json::json!({ "type": Type.clone() }),
				))
			},

			"debug.registerDebugAdapterTrackerFactory" => {
				let Type = Arg_Str(args, 0, method)?;

				let Disposable =
					API.debug.RegisterDebugAdapterTrackerFactory(&Type);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Type,
					Disposable,
					serde_json::json!({ "type": Type.clone() }),
				))
			},

			"debug.startDebugging" => {
				let Config =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				API.debug
					.StartDebugging(Config)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"debug.stopDebugging" => {
				API.debug
					.StopDebugging()
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"debug.activeDebugSession" => {
				let Session = API
					.debug
					.ActiveDebugSession()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Session))
			},

			"debug.activeDebugConsole" => {
				let Console = API
					.debug
					.ActiveDebugConsole()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Console))
			},

			"debug.activeStackItem" => {
				let Item = API
					.debug
					.ActiveStackItem()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Item))
			},

			"debug.breakpoints" => {
				let Breakpoints = API
					.debug
					.Breakpoints()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Breakpoints))
			},

			"debug.addBreakpoints" => {
				let Breakpoints = Arg_Array(args, 0);

				API.debug
					.AddBreakpoints(Breakpoints)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"debug.removeBreakpoints" => {
				let Breakpoints = Arg_Array(args, 0);

				API.debug
					.RemoveBreakpoints(Breakpoints)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"debug.asDebugSourceUri" => {
				let Source =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let Uri = API
					.debug
					.AsDebugSourceUri(Source)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Uri))
			},

			"debug.onDidStartDebugSession" => {
				let Disposable = API.debug.OnDidStartDebugSession();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"debug.onDidTerminateDebugSession" => {
				let Disposable = API.debug.OnDidTerminateDebugSession();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"debug.onDidChangeBreakpoints" => {
				let Disposable = API.debug.OnDidChangeBreakpoints();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"debug.onDidChangeActiveDebugSession" => {
				let Disposable = API.debug.OnDidChangeActiveDebugSession();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"debug.onDidChangeActiveStackItem" => {
				let Disposable = API.debug.OnDidChangeActiveStackItem();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"debug.onDidReceiveDebugSessionCustomEvent" => {
				let Disposable =
					API.debug.OnDidReceiveDebugSessionCustomEvent();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"scm.createSourceControl" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable = API.scm.RegisterSourceControl(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"scm.inputBox" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.scm.InputBox(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"comments.createCommentController" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable =
					API.comments.CreateCommentController(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"notebooks.registerNotebookSerializer" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable =
					API.notebooks.RegisterNotebookSerializer(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"notebooks.createNotebookController" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable =
					API.notebooks.CreateNotebookController(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"notebooks.createRendererMessaging" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.notebooks.CreateRendererMessaging(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"notebooks.registerNotebookCellStatusBarItemProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API
					.notebooks
					.RegisterNotebookCellStatusBarItemProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"notebooks.createNotebookControllerDetectionTask" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable =
					API.notebooks.CreateNotebookControllerDetectionTask(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"notebooks.registerKernelSourceActionProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable =
					API.notebooks.RegisterKernelSourceActionProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"lm.selectChatModels" => {
				let Selector =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let Models = API
					.lm
					.SelectChatModels(Selector)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Models))
			},

			"lm.tools" => {
				let Tools = API
					.lm
					.Tools()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Tools))
			},

			"lm.invokeTool" => {
				let Name = Arg_Str(args, 0, method)?;

				let Input =
					args.get(1).cloned().unwrap_or(serde_json::Value::Null);

				let Result = API
					.lm
					.InvokeTool(&Name, Input)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(Result)
			},

			"lm.onDidChangeChatModels" => {
				let Disposable = API.lm.OnDidChangeChatModels();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"lm.registerTool" => {
				let Name = Arg_Str(args, 0, method)?;

				let Disposable = API.lm.RegisterTool(&Name);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Name,
					Disposable,
					serde_json::json!({ "name": Name.clone() }),
				))
			},

			"lm.registerMcpServerDefinitionProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable =
					API.lm.RegisterMcpServerDefinitionProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"lm.registerLanguageModelChatProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable = API.lm.RegisterChatModelProvider(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"lm.computeEmbeddings" => {
				let Input =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let Result = API
					.lm
					.ComputeEmbeddings(Input)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(Result)
			},

			"lm.embeddingModels" => {
				let Models = API
					.lm
					.EmbeddingModels()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Models))
			},

			"lm.registerEmbeddingsProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.lm.RegisterEmbeddingsProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"lm.registerToolDefinition" => {
				let Name = Arg_Str(args, 0, method)?;

				let Disposable = API.lm.RegisterToolDefinition(&Name);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Name,
					Disposable,
					serde_json::json!({ "name": Name.clone() }),
				))
			},

			"lm.fileIsIgnored" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Ignored = API
					.lm
					.FileIsIgnored(&URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Ignored))
			},

			"lm.registerIgnoredFileProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.lm.RegisterIgnoredFileProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"lm.mcpServerDefinitions" => {
				let Definitions = API
					.lm
					.McpServerDefinitions()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Definitions))
			},

			"lm.onDidChangeMcpServerDefinitions" => {
				let Disposable = API.lm.OnDidChangeMcpServerDefinitions();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"lm.onDidChangeEmbeddingModels" => {
				let Disposable = API.lm.OnDidChangeEmbeddingModels();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"lm.onDidChangeChatRequestTools" => {
				let Disposable = API.lm.OnDidChangeChatRequestTools();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"authentication.getSession" => {
				let ProviderID = Arg_Str(args, 0, method)?;

				let Scopes = Arg_Strings(args, 1);

				let Session = API
					.authentication
					.GetSession(&ProviderID, Scopes)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Session))
			},

			"authentication.getAccounts" => {
				let ProviderID = Arg_Str(args, 0, method)?;

				let Accounts = API
					.authentication
					.GetAccounts(&ProviderID)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Accounts))
			},

			"authentication.onDidChangeSessions" => {
				let ProviderID = Arg_Str(args, 0, method)?;

				let Disposable =
					API.authentication.OnDidChangeSessions(&ProviderID);

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"authentication.registerAuthenticationProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable = API
					.authentication
					.RegisterAuthenticationProvider(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"tests.createTestController" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable = API.tests.CreateTestController(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"chat.createChatParticipant" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable = API.chat.CreateChatParticipant(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"l10n.t" => {
				let Message = Arg_Str(args, 0, method)?;

				let Values = if args.len() > 1 {
					args[1..].to_vec()
				} else {
					Vec::new()
				};

				Ok(serde_json::json!(API.l10n.T(&Message, &Values)))
			},

			"l10n.bundle" => Ok(API.l10n.Bundle()),

			"l10n.uri" => Ok(serde_json::json!(API.l10n.Uri())),

			_ => {
				Err(anyhow::anyhow!(
					"Built-in API method is not dispatched: {}",
					method
				))
			},
		}
	}

	/// Register a custom API method
	pub async fn RegisterMethod(
		&self,

		name:&str,

		description:&str,

		parameters:Option<serde_json::Value>,

		returns:Option<serde_json::Value>,

		is_async:bool,

		handler:Option<
			Arc<
				dyn Fn(&str, &[serde_json::Value]) -> Result<serde_json::Value>
					+ Send
					+ Sync,
			>,
		>,
	) -> Result<()> {
		if self.api_methods.contains_key(name) {
			dev_log!(
				"extensions",
				"warn: API method already registered: {}",
				name
			);
		}

		let _ = self.api_methods.insert(
			name.to_string(),
			APIMethodInfo {
				builtin:None,

				call_count:0,

				description:description.to_string(),

				handler,

				is_async,

				name:name.to_string(),

				parameters,

				returns,

				total_time_us:0,
			},
		);

		dev_log!("extensions", "Registered API method: {}", name);

		Ok(())
	}

	/// Create an API context for an extension
	pub async fn CreateContext(&self, extension_id:&str) -> Result<APIContext> {
		let context_id = format!("{}-{}", extension_id, uuid::Uuid::new_v4());

		let context = APIContext {
			active_editor:None,

			context_id:context_id.clone(),

			created_at:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),

			extension_id:extension_id.to_string(),

			selections:Vec::new(),

			workspace_folder:None,
		};

		let _ = self.contexts.insert(context_id.clone(), context.clone());

		// Update stats
		let mut Active = 0usize;

		let _ = self.contexts.scan::<String, ()>(.., |_, _| {
			Active += 1;

			std::ops::ControlFlow::Continue(())
		});

		let mut stats = self.stats.write().await;

		stats.active_contexts = Active;

		dev_log!(
			"extensions",
			"Created API context for extension: {}",
			extension_id
		);

		Ok(context)
	}

	/// Get an API context
	pub async fn GetContext(&self, context_id:&str) -> Option<APIContext> {
		self.contexts.get_cloned(context_id)
	}

	/// Update an API context
	pub async fn UpdateContext(&self, context:APIContext) -> Result<()> {
		let _ = self.contexts.insert(context.context_id.clone(), context);

		// Refresh the active context count after the upsert
		let mut Active = 0usize;

		let _ = self.contexts.scan::<String, ()>(.., |_, _| {
			Active += 1;

			std::ops::ControlFlow::Continue(())
		});

		let mut stats = self.stats.write().await;

		stats.active_contexts = Active;

		Ok(())
	}

	/// Remove an API context
	pub async fn RemoveContext(&self, context_id:&str) -> Result<bool> {
		let removed = self.contexts.remove(context_id).is_some();

		if removed {
			let mut Active = 0usize;

			let _ = self.contexts.scan::<String, ()>(.., |_, _| {
				Active += 1;

				std::ops::ControlFlow::Continue(())
			});

			let mut stats = self.stats.write().await;

			stats.active_contexts = Active;
		}

		Ok(removed)
	}

	/// Handle an API call from an extension
	pub async fn Call(
		&self,

		request:APICallRequest,
	) -> Result<APICallResponse> {
		let start = std::time::Instant::now();

		dev_log!(
			"extensions",
			"Handling API call: {} from extension {}",
			request.api_method,
			request.extension_id
		);

		// Check if method exists
		let exists = self.api_methods.contains_key(&request.api_method);

		if !exists {
			return Ok(APICallResponse {
				correlation_id:request.correlation_id,
				data:None,
				error:Some(format!(
					"API method not found: {}",
					request.api_method
				)),
				success:false,
			});
		}

		// Execute the registered handler for the method.
		let result = self
			.ExecuteMethod(
				&request.extension_id,
				&request.api_method,
				&request.arguments,
			)
			.await;

		let elapsed_us = start.elapsed().as_micros() as u64;

		// Update statistics
		let mut stats = self.stats.write().await;

		stats.total_calls += 1;

		if result.is_ok() {
			stats.successful_calls += 1;
		} else {
			stats.failed_calls += 1;
		}

		// Update average latency across every dispatched call
		stats.avg_latency_us = (stats.avg_latency_us * (stats.total_calls - 1)
			+ elapsed_us)
			/ stats.total_calls;

		// Update method statistics
		{
			self.api_methods.update(&request.api_method, |_, method| {
				method.call_count += 1;

				method.total_time_us += elapsed_us;
			});
		}

		dev_log!(
			"extensions",
			"API call {} completed in {}µs",
			request.api_method,
			elapsed_us
		);

		match result {
			Ok(data) => {
				Ok(APICallResponse {
					correlation_id:request.correlation_id,
					data:Some(data),
					error:None,
					success:true,
				})
			},

			Err(e) => {
				Ok(APICallResponse {
					correlation_id:request.correlation_id,
					data:None,
					error:Some(e.to_string()),
					success:false,
				})
			},
		}
	}

	/// Execute an API method by dispatching to its built-in or registered
	/// handler.
	async fn ExecuteMethod(
		&self,

		extension_id:&str,

		method_name:&str,

		arguments:&[serde_json::Value],
	) -> Result<serde_json::Value> {
		let Entry = self
			.api_methods
			.read(method_name, |_, method_info| {
				(method_info.builtin.clone(), method_info.handler.clone())
			})
			.ok_or_else(|| {
				anyhow::anyhow!("Method not registered: {}", method_name)
			})?;

		if let Some(Builtin) = Entry.0 {
			return self
				.DispatchBuiltin(extension_id, &Builtin, arguments)
				.await;
		}

		match Entry.1 {
			Some(handler) => handler(extension_id, arguments),

			None => {
				Err(anyhow::anyhow!("Method '{}' has no handler", method_name))
			},
		}
	}

	/// Get API statistics
	pub async fn stats(&self) -> APIStats { self.stats.read().await.clone() }

	/// Get registered API methods
	pub async fn GetMethods(&self) -> Vec<APIMethodInfo> {
		let mut Methods = Vec::new();

		let _ = self.api_methods.scan::<String, ()>(.., |_, m| {
			Methods.push(APIMethodInfo {
				builtin:m.builtin.clone(),

				call_count:m.call_count,

				description:m.description.clone(),

				handler:m.handler.clone(),

				is_async:m.is_async,

				name:m.name.clone(),

				parameters:m.parameters.clone(),

				returns:m.returns.clone(),

				total_time_us:m.total_time_us,
			});

			std::ops::ControlFlow::Continue(())
		});

		Methods
	}

	/// Unregister an API method
	pub async fn UnregisterMethod(&self, name:&str) -> Result<bool> {
		let removed = self.api_methods.remove(name).is_some();

		if removed {
			dev_log!("extensions", "Unregistered API method: {}", name);
		}

		Ok(removed)
	}
}

impl Default for APIBridgeImpl {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	/// Built-in methods are registered and answer through `Call`; an unknown
	/// method is refused with `success: false`.
	#[tokio::test]
	async fn BuiltinMethodsAnswer() {
		let Bridge = APIBridgeImpl::new();

		let Names = Bridge
			.GetMethods()
			.await
			.into_iter()
			.map(|M| M.name)
			.collect::<Vec<_>>();

		assert!(Names.contains(&"env.appName".to_string()));

		assert!(Names.contains(&"extensions.all".to_string()));

		assert!(Names.contains(&"workspace.getConfiguration".to_string()));

		assert!(Names.contains(&"commands.registerCommand".to_string()));

		assert!(Names.contains(&"window.showQuickPick".to_string()));

		assert!(Names.contains(&"languages.match".to_string()));

		let Response = Bridge
			.Call(APICallRequest {
				api_method:"env.appName".to_string(),

				arguments:Vec::new(),

				correlation_id:None,

				extension_id:"test".to_string(),
			})
			.await
			.expect("call");

		assert!(Response.success);

		assert_eq!(Response.data, Some(serde_json::json!("VS Code")));

		let Configuration = Bridge
			.Call(APICallRequest {
				api_method:"workspace.getConfiguration".to_string(),

				arguments:vec![serde_json::json!("editor")],

				correlation_id:None,

				extension_id:"test".to_string(),
			})
			.await
			.expect("configuration call");

		assert!(Configuration.success);

		assert!(Configuration.data.unwrap_or_default().is_object());

		let Commands = Bridge
			.Call(APICallRequest {
				api_method:"commands.registerCommand".to_string(),

				arguments:vec![serde_json::json!("water.command")],

				correlation_id:None,

				extension_id:"test".to_string(),
			})
			.await
			.expect("register call");

		assert!(Commands.success);

		assert!(
			Bridge
				.GetMethods()
				.await
				.iter()
				.any(|M| M.name == "commands.registerCommand")
		);

		assert!(
			!Bridge
				.Call(APICallRequest {
					api_method:"no.such.method".to_string(),

					arguments:Vec::new(),

					correlation_id:None,

					extension_id:"test".to_string(),
				})
				.await
				.expect("call")
				.success
		);
	}

	#[tokio::test]
	async fn test_api_bridge_creation() {
		let bridge = APIBridgeImpl::new();

		let stats = bridge.stats().await;

		assert_eq!(stats.total_calls, 0);

		assert_eq!(stats.successful_calls, 0);
	}

	#[tokio::test]
	async fn test_context_creation() {
		let bridge = APIBridgeImpl::new();

		let context = bridge.CreateContext("test.ext").await.unwrap();

		assert_eq!(context.extension_id, "test.ext");

		assert!(!context.context_id.is_empty());
	}

	#[tokio::test]
	async fn test_method_registration() {
		let bridge = APIBridgeImpl::new();

		let result:Result<()> = bridge
			.RegisterMethod(
				"test.method",
				"Test method",
				None,
				None,
				false,
				None,
			)
			.await;

		assert!(result.is_ok());

		let methods:Vec<APIMethodInfo> = bridge.GetMethods().await;

		assert!(methods.iter().any(|m| m.name == "test.method"));
	}

	#[tokio::test]
	async fn test_api_call_request() {
		let request = APICallRequest {
			api_method:"test.method".to_string(),

			arguments:vec![serde_json::json!("arg1")],

			correlation_id:Some("test-id".to_string()),

			extension_id:"test.ext".to_string(),
		};

		assert_eq!(request.extension_id, "test.ext");

		assert_eq!(request.api_method, "test.method");

		assert_eq!(request.arguments.len(), 1);
	}

	#[test]
	fn test_selection_default() {
		let selection = Selection::default();

		assert_eq!(selection.start_line, 0);

		assert_eq!(selection.end_line, 0);
	}
}
