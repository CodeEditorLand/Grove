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
//! - Event built-ins (`*.onDid*`/`*.onWill*`) record the calling extension in
//!   `event_subscriptions`; provider-registration built-ins record
//!   `(method, id) -> extension_id` in `provider_registrations`.
//! - `SetEventDispatcher(Some(dispatcher))` wires a live-guest dispatcher:
//!   `EmitEvent(event, payload)` delivers the event to subscribed extensions
//!   through the dispatcher, and `InvokeProviderCallback(provider, id,
//!   callback, args)` routes a provider callback to the registering
//!   extension's guest through `GuestEventDispatcher::CallProvider`.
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
//! - Provider registrations are keyed by the method's first string argument;
//!   registrations whose first argument is an object/selector (for example
//!   `languages.registerCompletionItemProvider`) are not tracked for callback
//!   routing.
//! - Subscription and registration records are not removed when the returned
//!   `Disposable` is disposed; the bridge observes calls, not disposal.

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

/// Placeholder completion provider used by the `languages.registerCompletionItemProvider`
/// bridge built-in; the provider object itself is not transported.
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
			base64::engine::general_purpose::STANDARD
				.decode(Text)
				.map_err(|e| {
					anyhow::anyhow!("{}: invalid base64: {}", Method, e)
				})
		},

		serde_json::Value::Object(Object) => {
			if let Some(serde_json::Value::String(Text)) = Object.get("base64") {
				base64::engine::general_purpose::STANDARD
					.decode(Text)
					.map_err(|e| {
						anyhow::anyhow!("{}: invalid base64: {}", Method, e)
					})
			} else if let Some(serde_json::Value::String(Text)) =
				Object.get("contentBase64")
			{
				base64::engine::general_purpose::STANDARD
					.decode(Text)
					.map_err(|e| {
						anyhow::anyhow!("{}: invalid base64: {}", Method, e)
					})
			} else if let Some(Inner) = Object.get("bytes") {
				ParseBytes(Inner, Method)
			} else if let Some(Inner) = Object.get("content") {
				ParseBytes(Inner, Method)
			} else if let Some(serde_json::Value::String(Text)) =
				Object.get("data")
			{
				base64::engine::general_purpose::STANDARD
					.decode(Text)
					.map_err(|e| {
						anyhow::anyhow!("{}: invalid base64: {}", Method, e)
					})
			} else {
				Err(anyhow::anyhow!(
					"{}: object has no base64/bytes/data/content field",
					Method
				))
			}
		},

		_ => Err(anyhow::anyhow!(
			"{} needs a byte array, base64 string or object",
			Method
		)),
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

			event_dispatcher:Arc::new(std::sync::RwLock::new(None)),

			event_subscriptions:Arc::new(BBTreeMap::new()),

			provider_registrations:Arc::new(BBTreeMap::new()),

			stats:Arc::new(RwLock::new(APIStats::default())),
		};

		bridge.RegisterBuiltinMethods();

		bridge
	}

	/// Register every built-in method name with the shared dispatcher.
	fn RegisterBuiltinMethods(&self) {
		let Methods = [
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
			("languages.registerCompletionItemProvider", "Register a completion provider"),
			("languages.registerHoverProvider", "Register a hover provider"),
			("languages.registerDefinitionProvider", "Register a definition provider"),
			("languages.registerReferenceProvider", "Register a reference provider"),
			("languages.registerCodeActionsProvider", "Register a code-action provider"),
			("languages.registerDocumentHighlightProvider", "Register a highlight provider"),
			("languages.registerDocumentSymbolProvider", "Register a symbol provider"),
			("languages.registerWorkspaceSymbolProvider", "Register a workspace symbol provider"),
			("languages.registerRenameProvider", "Register a rename provider"),
			("languages.registerDocumentFormattingEditProvider", "Register a formatting provider"),
			("languages.registerDocumentRangeFormattingEditProvider", "Register a range formatting provider"),
			("languages.registerOnTypeFormattingEditProvider", "Register an on-type formatting provider"),
			("languages.registerSignatureHelpProvider", "Register a signature-help provider"),
			("languages.registerCodeLensProvider", "Register a code-lens provider"),
			("languages.registerFoldingRangeProvider", "Register a folding-range provider"),
			("languages.registerSelectionRangeProvider", "Register a selection-range provider"),
			("languages.registerDocumentSemanticTokensProvider", "Register a semantic-tokens provider"),
			("languages.registerDocumentRangeSemanticTokensProvider", "Register a range semantic-tokens provider"),
			("languages.registerInlayHintsProvider", "Register an inlay-hints provider"),
			("languages.registerTypeHierarchyProvider", "Register a type-hierarchy provider"),
			("languages.registerCallHierarchyProvider", "Register a call-hierarchy provider"),
			("languages.registerLinkedEditingRangeProvider", "Register a linked-editing provider"),
			("languages.registerDeclarationProvider", "Register a declaration provider"),
			("languages.registerImplementationProvider", "Register an implementation provider"),
			("languages.registerTypeDefinitionProvider", "Register a type-definition provider"),
			("languages.registerDocumentLinkProvider", "Register a document-link provider"),
			("languages.registerColorProvider", "Register a color provider"),
			("languages.registerDocumentDropEditProvider", "Register a drop-edit provider"),
			("languages.registerDocumentPasteEditProvider", "Register a paste-edit provider"),
			("languages.registerEvaluatableExpressionProvider", "Register an evaluatable-expression provider"),
			("languages.registerInlineValuesProvider", "Register an inline-values provider"),
			("languages.registerInlineCompletionItemProvider", "Register an inline-completion provider"),
			("languages.registerMultiDocumentHighlightProvider", "Register a multi-document highlight provider"),
			("languages.registerNewSymbolNamesProvider", "Register a new-symbol-names provider"),
			("languages.registerStructuralDiffProvider", "Register a structural-diff provider"),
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
		let _ = self.provider_registrations.insert(
			format!("{}:{}", method, id),
			extension_id.to_string(),
		);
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
		let Subscribers =
			self.GetEventSubscriptions(event).await;

		if Subscribers.is_empty() {
			return Vec::new();
		}

		let Dispatcher = self
			.event_dispatcher
			.read()
			.ok()
			.and_then(|Slot| Slot.clone());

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
			match Dispatcher.DispatchEvent(&extension_id, event, payload).await {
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

		let Dispatcher = self
			.event_dispatcher
			.read()
			.ok()
			.and_then(|Slot| Slot.clone());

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
			if let Ok(ID) = Arg_Str(args, 0, method) {
				self.RecordProviderRegistration(extension_id, method, &ID);
			}
		}

		let API = &self.api;

		match method {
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

			"env.createTelemetryLogger" => Ok(serde_json::json!({})),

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
				Ok(serde_json::json!(API.commands.GetCommands()))
			},

			"commands.registerCommand" => {
				let ID = Arg_Str(args, 0, method)?;

				API.commands
					.RegisterCommand(
						ID.clone(),
						Box::new(|_| Ok(serde_json::Value::Null)),
					)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!({ "id": ID }))
			},

			"commands.registerTextEditorCommand" => {
				let ID = Arg_Str(args, 0, method)?;

				API.commands
					.RegisterTextEditorCommand(
						ID.clone(),
						Box::new(|_| Ok(serde_json::Value::Null)),
					)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!({ "id": ID }))
			},

			"commands.executeCommand" => {
				let ID = Arg_Str(args, 0, method)?;

				let CommandArgs = if args.len() > 1 {
					args[1..].to_vec()
				} else {
					Vec::new()
				};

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
				let _ = API.extensions.OnDidChange();

				Ok(serde_json::json!(true))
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

				let _ =
					API.workspace.RegisterTextDocumentContentProvider(&Scheme);

				Ok(serde_json::json!(true))
			},

			"workspace.registerFileSystemProvider" => {
				let Scheme = Arg_Str(args, 0, method)?;

				let _ = API.workspace.RegisterFileSystemProvider(&Scheme);

				Ok(serde_json::json!(true))
			},

			"workspace.registerNotebookSerializer" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API.workspace.RegisterNotebookSerializer(&ID);

				Ok(serde_json::json!(true))
			},

			"workspace.registerTaskProvider" => {
				let Type = Arg_Str(args, 0, method)?;

				let _ = API.workspace.RegisterTaskProvider(&Type);

				Ok(serde_json::json!(true))
			},

			"workspace.registerTimelineProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API.workspace.RegisterTimelineProvider(&ID);

				Ok(serde_json::json!(true))
			},

			"workspace.registerWorkspaceTimelineProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API.workspace.RegisterWorkspaceTimelineProvider(&ID);

				Ok(serde_json::json!(true))
			},

			"workspace.createFileSystemWatcher" => {
				let Glob = Arg_Str(args, 0, method)?;

				let _ = API.workspace.CreateFileSystemWatcher(&Glob);

				Ok(serde_json::json!(true))
			},

			"workspace.onDidChangeTextDocument" => {
				let _ = API.workspace.OnDidChangeTextDocument();

				Ok(serde_json::json!(true))
			},

			"workspace.onDidOpenTextDocument" => {
				let _ = API.workspace.OnDidOpenTextDocument();

				Ok(serde_json::json!(true))
			},

			"workspace.onDidCloseTextDocument" => {
				let _ = API.workspace.OnDidCloseTextDocument();

				Ok(serde_json::json!(true))
			},

			"workspace.onDidSaveTextDocument" => {
				let _ = API.workspace.OnDidSaveTextDocument();

				Ok(serde_json::json!(true))
			},

			"workspace.onWillSaveTextDocument" => {
				let _ = API.workspace.OnWillSaveTextDocument();

				Ok(serde_json::json!(true))
			},

			"workspace.onDidChangeConfiguration" => {
				let _ = API.workspace.OnDidChangeConfiguration();

				Ok(serde_json::json!(true))
			},

			"workspace.onDidChangeWorkspaceFolders" => {
				let _ = API.workspace.OnDidChangeWorkspaceFolders();

				Ok(serde_json::json!(true))
			},

			"workspace.onDidCreateFiles" => {
				let _ = API.workspace.OnDidCreateFiles();

				Ok(serde_json::json!(true))
			},

			"workspace.onDidDeleteFiles" => {
				let _ = API.workspace.OnDidDeleteFiles();

				Ok(serde_json::json!(true))
			},

			"workspace.onDidRenameFiles" => {
				let _ = API.workspace.OnDidRenameFiles();

				Ok(serde_json::json!(true))
			},

			"workspace.onWillCreateFiles" => {
				let _ = API.workspace.OnWillCreateFiles();

				Ok(serde_json::json!(true))
			},

			"workspace.onWillDeleteFiles" => {
				let _ = API.workspace.OnWillDeleteFiles();

				Ok(serde_json::json!(true))
			},

			"workspace.onWillRenameFiles" => {
				let _ = API.workspace.OnWillRenameFiles();

				Ok(serde_json::json!(true))
			},

			"workspace.onDidGrantWorkspaceTrust" => {
				let _ = API.workspace.OnDidGrantWorkspaceTrust();

				Ok(serde_json::json!(true))
			},

			"workspace.onDidChangeNotebookDocument" => {
				let _ = API.workspace.OnDidChangeNotebookDocument();

				Ok(serde_json::json!(true))
			},

			"workspace.onDidOpenNotebookDocument" => {
				let _ = API.workspace.OnDidOpenNotebookDocument();

				Ok(serde_json::json!(true))
			},

			"workspace.onDidCloseNotebookDocument" => {
				let _ = API.workspace.OnDidCloseNotebookDocument();

				Ok(serde_json::json!(true))
			},

			"workspace.onDidSaveNotebookDocument" => {
				let _ = API.workspace.OnDidSaveNotebookDocument();

				Ok(serde_json::json!(true))
			},

			"workspace.onWillSaveNotebookDocument" => {
				let _ = API.workspace.OnWillSaveNotebookDocument();

				Ok(serde_json::json!(true))
			},

			"window.showInformationMessage" => {
				let Message = Arg_Str_Or(args, 0, "");

				API.window
					.ShowInformationMessage(Message)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!("OK"))
			},

			"window.showWarningMessage" => {
				let Message = Arg_Str_Or(args, 0, "");

				API.window
					.ShowWarningMessage(Message)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!("OK"))
			},

			"window.showErrorMessage" => {
				let Message = Arg_Str_Or(args, 0, "");

				API.window
					.ShowErrorMessage(Message)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!("OK"))
			},

			"window.showQuickPick" => {
				let Items = Arg_Strings(args, 0);

				let Selection = API
					.window
					.ShowQuickPick(Items)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Selection))
			},

			"window.showInputBox" => {
				let Prompt = Arg_Str_Or(args, 0, "");

				let Value = API
					.window
					.ShowInputBox(Prompt)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Value))
			},

			"window.showOpenDialog" => {
				let Options =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let Paths = API
					.window
					.ShowOpenDialog(Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Paths))
			},

			"window.showSaveDialog" => {
				let Options =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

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

				Ok(serde_json::json!(Folder))
			},

			"window.showTextDocument" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Editor = API
					.window
					.ShowTextDocument(URI)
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

				let _ = API.window.CreateOutputChannel(Name.clone());

				Ok(serde_json::json!({ "name": Name }))
			},

			"window.createTerminal" => {
				let Name = Arg_Str_Or(args, 0, "terminal");

				let Shell = Arg_Str_Or(args, 1, "");

				let _ = API.window.CreateTerminal(&Name, &Shell);

				Ok(serde_json::json!({ "name": Name }))
			},

			"window.createWebviewPanel" => {
				let ID = Arg_Str(args, 0, method)?;

				let Title = Arg_Str_Or(args, 1, "");

				let _ = API.window.CreateWebviewPanel(&ID, &Title);

				Ok(serde_json::json!({ "id": ID }))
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

				Ok(Item)
			},

			"window.setStatusBarMessage" => {
				let Text = Arg_Str(args, 0, method)?;

				let Timeout = args.get(1).and_then(serde_json::Value::as_u64);

				let _ = API.window.SetStatusBarMessage(&Text, Timeout);

				Ok(serde_json::json!(true))
			},

			"window.withProgress" => {
				let Options =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				API.window
					.WithProgress(Options)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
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

			"window.state" => Ok(API.window.State()),

			"window.activeColorTheme" => Ok(API.window.ActiveColorTheme()),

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

				let _ = API.window.RegisterWebviewViewProvider(&ID);

				Ok(serde_json::json!(true))
			},

			"window.registerWebviewPanelSerializer" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API.window.RegisterWebviewPanelSerializer(&ID);

				Ok(serde_json::json!(true))
			},

			"window.registerUriHandler" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API.window.RegisterUriHandler(&ID);

				Ok(serde_json::json!(true))
			},

			"window.registerTreeDataProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API.window.RegisterTreeDataProvider(&ID);

				Ok(serde_json::json!(true))
			},

			"window.createTreeView" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API.window.CreateTreeView(&ID);

				Ok(serde_json::json!(true))
			},

			"window.registerCustomEditorProvider" => {
				let ViewType = Arg_Str(args, 0, method)?;

				let _ = API.window.RegisterCustomEditorProvider(&ViewType);

				Ok(serde_json::json!(true))
			},

			"window.registerFileDecorationProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API.window.RegisterFileDecorationProvider(&ID);

				Ok(serde_json::json!(true))
			},

			"window.createTextEditorDecorationType" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API.window.CreateTextEditorDecorationType(&ID);

				Ok(serde_json::json!(true))
			},

			"window.createQuickPick" => {
				let _ = API.window.CreateQuickPick();

				Ok(serde_json::json!(true))
			},

			"window.createInputBox" => {
				let _ = API.window.CreateInputBox();

				Ok(serde_json::json!(true))
			},

			"window.registerTerminalProfileProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API.terminal.RegisterTerminalProfileProvider(&ID);

				Ok(serde_json::json!(true))
			},

			"window.registerTerminalLinkProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API.terminal.RegisterTerminalLinkProvider(&ID);

				Ok(serde_json::json!(true))
			},

			"window.onDidChangeActiveTextEditor" => {
				let _ = API.window.OnDidChangeActiveTextEditor();

				Ok(serde_json::json!(true))
			},

			"window.onDidChangeVisibleTextEditors" => {
				let _ = API.window.OnDidChangeVisibleTextEditors();

				Ok(serde_json::json!(true))
			},

			"window.onDidChangeTextEditorSelection" => {
				let _ = API.window.OnDidChangeTextEditorSelection();

				Ok(serde_json::json!(true))
			},

			"window.onDidChangeActiveColorTheme" => {
				let _ = API.window.OnDidChangeActiveColorTheme();

				Ok(serde_json::json!(true))
			},

			"window.onDidOpenTerminal" => {
				let _ = API.window.OnDidOpenTerminal();

				Ok(serde_json::json!(true))
			},

			"window.onDidCloseTerminal" => {
				let _ = API.window.OnDidCloseTerminal();

				Ok(serde_json::json!(true))
			},

			"window.onDidChangeActiveTerminal" => {
				let _ = API.window.OnDidChangeActiveTerminal();

				Ok(serde_json::json!(true))
			},

			"window.onDidChangeTerminalState" => {
				let _ = API.window.OnDidChangeTerminalState();

				Ok(serde_json::json!(true))
			},

			"window.onDidChangeTerminalShellIntegration" => {
				let _ = API.window.OnDidChangeTerminalShellIntegration();

				Ok(serde_json::json!(true))
			},

			"window.onDidStartTerminalShellExecution" => {
				let _ = API.window.OnDidStartTerminalShellExecution();

				Ok(serde_json::json!(true))
			},

			"window.onDidEndTerminalShellExecution" => {
				let _ = API.window.OnDidEndTerminalShellExecution();

				Ok(serde_json::json!(true))
			},

			"window.onDidChangeTextEditorVisibleRanges" => {
				let _ = API.window.OnDidChangeTextEditorVisibleRanges();

				Ok(serde_json::json!(true))
			},

			"window.onDidChangeTextEditorOptions" => {
				let _ = API.window.OnDidChangeTextEditorOptions();

				Ok(serde_json::json!(true))
			},

			"window.onDidChangeTextEditorViewColumn" => {
				let _ = API.window.OnDidChangeTextEditorViewColumn();

				Ok(serde_json::json!(true))
			},

			"window.onDidChangeWindowState" => {
				let _ = API.window.OnDidChangeWindowState();

				Ok(serde_json::json!(true))
			},

			"window.onDidChangeActiveNotebookEditor" => {
				let _ = API.window.OnDidChangeActiveNotebookEditor();

				Ok(serde_json::json!(true))
			},

			"window.onDidChangeVisibleNotebookEditors" => {
				let _ = API.window.OnDidChangeVisibleNotebookEditors();

				Ok(serde_json::json!(true))
			},

			"window.onDidChangeNotebookEditorSelection" => {
				let _ = API.window.OnDidChangeNotebookEditorSelection();

				Ok(serde_json::json!(true))
			},

			"window.onDidChangeNotebookEditorVisibleRanges" => {
				let _ = API.window.OnDidChangeNotebookEditorVisibleRanges();

				Ok(serde_json::json!(true))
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

				let _ = API.languages.CreateDiagnosticCollection(Name);

				Ok(serde_json::json!(true))
			},

			"languages.setLanguageConfiguration" => {
				let Language = Arg_Str(args, 0, method)?;

				let _ = API.languages.SetLanguageConfiguration(Language);

				Ok(serde_json::json!(true))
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

				let _ = API.languages.CreateLanguageStatusItem(&ID, &Selector);

				Ok(serde_json::json!(true))
			},

			"languages.onDidChangeDiagnostics" => {
				let _ = API.languages.OnDidChangeDiagnostics();

				Ok(serde_json::json!(true))
			},

			"languages.registerCompletionItemProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Triggers = Arg_Strings(args, 2);

				let _ = API
					.languages
					.RegisterCompletionItemProvider(
						Selector,
						EmptyCompletionProvider,
						Some(Triggers),
					)
					.await;

				Ok(serde_json::json!(true))
			},

			"languages.registerHoverProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterHoverProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerDefinitionProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterDefinitionProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerReferenceProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterReferenceProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerCodeActionsProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterCodeActionsProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerDocumentHighlightProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ =
					API.languages.RegisterDocumentHighlightProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerDocumentSymbolProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterDocumentSymbolProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerWorkspaceSymbolProvider" => {
				let _ = API.languages.RegisterWorkspaceSymbolProvider();

				Ok(serde_json::json!(true))
			},

			"languages.registerRenameProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterRenameProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerDocumentFormattingEditProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API
					.languages
					.RegisterDocumentFormattingEditProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerDocumentRangeFormattingEditProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API
					.languages
					.RegisterDocumentRangeFormattingEditProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerOnTypeFormattingEditProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API
					.languages
					.RegisterOnTypeFormattingEditProvider(Selector, Vec::new());

				Ok(serde_json::json!(true))
			},

			"languages.registerSignatureHelpProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterSignatureHelpProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerCodeLensProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterCodeLensProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerFoldingRangeProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterFoldingRangeProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerSelectionRangeProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterSelectionRangeProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerDocumentSemanticTokensProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API
					.languages
					.RegisterDocumentSemanticTokensProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerDocumentRangeSemanticTokensProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API
					.languages
					.RegisterDocumentRangeSemanticTokensProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerInlayHintsProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterInlayHintsProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerTypeHierarchyProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterTypeHierarchyProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerCallHierarchyProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterCallHierarchyProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerLinkedEditingRangeProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ =
					API.languages.RegisterLinkedEditingRangeProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerDeclarationProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterDeclarationProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerImplementationProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterImplementationProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerTypeDefinitionProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterTypeDefinitionProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerDocumentLinkProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterDocumentLinkProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerColorProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterColorProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerDocumentDropEditProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ =
					API.languages.RegisterDocumentDropEditProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerDocumentPasteEditProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ =
					API.languages.RegisterDocumentPasteEditProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerEvaluatableExpressionProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API
					.languages
					.RegisterEvaluatableExpressionProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerInlineValuesProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterInlineValuesProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerInlineCompletionItemProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API
					.languages
					.RegisterInlineCompletionItemProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerMultiDocumentHighlightProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API
					.languages
					.RegisterMultiDocumentHighlightProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerNewSymbolNamesProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterNewSymbolNamesProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"languages.registerStructuralDiffProvider" => {
				let Selector = Arg_Selector(args, 0);

				let _ = API.languages.RegisterStructuralDiffProvider(Selector);

				Ok(serde_json::json!(true))
			},

			"tasks.registerTaskProvider" => {
				let Type = Arg_Str(args, 0, method)?;

				let _ = API.tasks.RegisterTaskProvider(&Type);

				Ok(serde_json::json!(true))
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
				let _ = API.tasks.OnDidStartTask();

				Ok(serde_json::json!(true))
			},

			"tasks.onDidEndTask" => {
				let _ = API.tasks.OnDidEndTask();

				Ok(serde_json::json!(true))
			},

			"tasks.onDidStartTaskProcess" => {
				let _ = API.tasks.OnDidStartTaskProcess();

				Ok(serde_json::json!(true))
			},

			"tasks.onDidEndTaskProcess" => {
				let _ = API.tasks.OnDidEndTaskProcess();

				Ok(serde_json::json!(true))
			},

			"debug.registerDebugConfigurationProvider" => {
				let Type = Arg_Str(args, 0, method)?;

				let _ = API.debug.RegisterDebugConfigurationProvider(&Type);

				Ok(serde_json::json!(true))
			},

			"debug.registerDebugAdapterDescriptorFactory" => {
				let Type = Arg_Str(args, 0, method)?;

				let _ = API.debug.RegisterDebugAdapterDescriptorFactory(&Type);

				Ok(serde_json::json!(true))
			},

			"debug.registerDebugAdapterTrackerFactory" => {
				let Type = Arg_Str(args, 0, method)?;

				let _ = API.debug.RegisterDebugAdapterTrackerFactory(&Type);

				Ok(serde_json::json!(true))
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
				let _ = API.debug.OnDidStartDebugSession();

				Ok(serde_json::json!(true))
			},

			"debug.onDidTerminateDebugSession" => {
				let _ = API.debug.OnDidTerminateDebugSession();

				Ok(serde_json::json!(true))
			},

			"debug.onDidChangeBreakpoints" => {
				let _ = API.debug.OnDidChangeBreakpoints();

				Ok(serde_json::json!(true))
			},

			"debug.onDidChangeActiveDebugSession" => {
				let _ = API.debug.OnDidChangeActiveDebugSession();

				Ok(serde_json::json!(true))
			},

			"debug.onDidChangeActiveStackItem" => {
				let _ = API.debug.OnDidChangeActiveStackItem();

				Ok(serde_json::json!(true))
			},

			"debug.onDidReceiveDebugSessionCustomEvent" => {
				let _ = API.debug.OnDidReceiveDebugSessionCustomEvent();

				Ok(serde_json::json!(true))
			},

			"scm.createSourceControl" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let _ = API.scm.RegisterSourceControl(&ID, &Label);

				Ok(serde_json::json!({ "id": ID }))
			},

			"scm.inputBox" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API.scm.InputBox(&ID);

				Ok(serde_json::json!(true))
			},

			"comments.createCommentController" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let _ = API.comments.CreateCommentController(&ID, &Label);

				Ok(serde_json::json!({ "id": ID }))
			},

			"notebooks.registerNotebookSerializer" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let _ = API.notebooks.RegisterNotebookSerializer(&ID, &Label);

				Ok(serde_json::json!(true))
			},

			"notebooks.createNotebookController" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let _ = API.notebooks.CreateNotebookController(&ID, &Label);

				Ok(serde_json::json!({ "id": ID }))
			},

			"notebooks.createRendererMessaging" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API.notebooks.CreateRendererMessaging(&ID);

				Ok(serde_json::json!(true))
			},

			"notebooks.registerNotebookCellStatusBarItemProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API
					.notebooks
					.RegisterNotebookCellStatusBarItemProvider(&ID);

				Ok(serde_json::json!(true))
			},

			"notebooks.createNotebookControllerDetectionTask" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API
					.notebooks
					.CreateNotebookControllerDetectionTask(&ID);

				Ok(serde_json::json!(true))
			},

			"notebooks.registerKernelSourceActionProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API
					.notebooks
					.RegisterKernelSourceActionProvider(&ID);

				Ok(serde_json::json!(true))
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
				let _ = API.lm.OnDidChangeChatModels();

				Ok(serde_json::json!(true))
			},

			"lm.registerTool" => {
				let Name = Arg_Str(args, 0, method)?;

				let _ = API.lm.RegisterTool(&Name);

				Ok(serde_json::json!(true))
			},

			"lm.registerMcpServerDefinitionProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let _ = API.lm.RegisterMcpServerDefinitionProvider(&ID);

				Ok(serde_json::json!(true))
			},

			"lm.registerLanguageModelChatProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let _ = API.lm.RegisterChatModelProvider(&ID, &Label);

				Ok(serde_json::json!(true))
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

				let _ = API.lm.RegisterEmbeddingsProvider(&ID);

				Ok(serde_json::json!(true))
			},

			"lm.registerToolDefinition" => {
				let Name = Arg_Str(args, 0, method)?;

				let _ = API.lm.RegisterToolDefinition(&Name);

				Ok(serde_json::json!(true))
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

				let _ = API.lm.RegisterIgnoredFileProvider(&ID);

				Ok(serde_json::json!(true))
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
				let _ = API.lm.OnDidChangeMcpServerDefinitions();

				Ok(serde_json::json!(true))
			},

			"lm.onDidChangeEmbeddingModels" => {
				let _ = API.lm.OnDidChangeEmbeddingModels();

				Ok(serde_json::json!(true))
			},

			"lm.onDidChangeChatRequestTools" => {
				let _ = API.lm.OnDidChangeChatRequestTools();

				Ok(serde_json::json!(true))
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

				let _ = API.authentication.OnDidChangeSessions(&ProviderID);

				Ok(serde_json::json!(true))
			},

			"authentication.registerAuthenticationProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let _ = API
					.authentication
					.RegisterAuthenticationProvider(&ID, &Label);

				Ok(serde_json::json!(true))
			},

			"tests.createTestController" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let _ = API.tests.CreateTestController(&ID, &Label);

				Ok(serde_json::json!({ "id": ID }))
			},

			"chat.createChatParticipant" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let _ = API.chat.CreateChatParticipant(&ID, &Label);

				Ok(serde_json::json!({ "id": ID }))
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
