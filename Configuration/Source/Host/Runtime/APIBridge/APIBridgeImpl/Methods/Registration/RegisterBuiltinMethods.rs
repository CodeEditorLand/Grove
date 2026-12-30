//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Registration::RegisterBuiltinMethods: Register every built-in method name with the shared dispatcher
//!
//! ## Contract
//!
//! - Register every built-in method name with the shared dispatcher.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register every built-in method name with the shared dispatcher.
	pub(in crate::Host::Runtime::APIBridge) fn RegisterBuiltinMethods(&self) {
		// Static read-only table: iterating by reference avoids copying the
		// whole tuple array onto the stack for every bridge construction.
		const BuiltinMethods:&[(&str, &str)] = &[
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

		for &(Name, Description) in BuiltinMethods {
			let _ = self.api_methods.insert(
				Name.to_string(),

				APIMethodInfo {
					builtin:Some(Cow::Borrowed(Name)),

					call_count:0,

					description:Cow::Borrowed(Description),

					handler:None,

					is_async:true,

					name:Cow::Borrowed(Name),

					parameters:None,

					returns:None,

					total_time_us:0,
				},
			);
		}

		dev_log!("extensions", "Registered built-in VS Code API methods");
	}
}

use std::{borrow::Cow, sync::Arc};

use bbtree::BBTreeMap;

use anyhow::Result;

use base64::Engine;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{
	API::{
		Types::{
			Completion::CompletionItem::Struct as CompletionItem,
			Document::TextDocumentIdentifier::Struct as TextDocumentIdentifier,
			Geometry::Position::Struct as Position,
		},
		VSCode::{
			Contract::{
				Disposable::Struct as Disposable,
				DocumentSelector::Type as DocumentSelector,
			},
			ExtensionSurface::VSCodeAPI::Struct as VSCodeAPI,
			LanguageSurface::CompletionItemProvider::{
				CompletionContext::Struct as CompletionContext,
				CompletionItemProvider::Trait as CompletionItemProviderTrait,
			},
			WorkspaceSurface::Workspace::WorkspaceFolder::Struct as WorkspaceFolder,
		},
	},
	Host::Runtime::APIBridge::{
		APIBridgeImpl::Struct,
		Contract::APIMethodInfo::Struct as APIMethodInfo,
		Session::Selection::Struct as Selection,
	},
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::Struct as EventDispatchResult,
		Struct as GuestEventDispatcher,
	},
	dev_log,
};
