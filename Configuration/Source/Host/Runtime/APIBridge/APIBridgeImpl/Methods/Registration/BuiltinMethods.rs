//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Registration::BuiltinMethods: the typed built-in API method rows
//!
//! ## Contract
//!
//! - `Shape::Enum` is the closed built-in method family: `Bridge` (`api.dispose`),
//!   `Event` (`*.onDid*`/`*.onWill*` subscriptions), `Handle` (per-object handle
//!   methods) and `Api` (namespace methods and properties).
//! - `Row` is one typed built-in method row (`Name`, `Description`, `Shape`);
//!   `Const: Table` is the one built-in method surface and `Rows()` returns its
//!   rows.
//! - `Validate(Table)` refuses an empty name, an empty description or a repeated
//!   name; `RegisterBuiltinMethods` registers one `APIMethodInfo` per row and
//!   the APIBridge test proves every row names a `DispatchBuiltin` arm and every
//!   arm names a row.
//!
//! ## Limits
//!
//! - Method names and descriptions are authored built-in surface policy rows;
//!   they do not derive from the upstream vscode.d.ts/extHost facts yet.

// Closed built-in API method family.
Common::Notice::Define_Closed_Module!(Shape, Default = Api, Bridge, Api, Event, Handle);

/// One typed built-in API method row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
	/// Built-in method name as dispatched by `DispatchBuiltin`.
	pub Name:&'static str,
	/// One-line method description surfaced by `GetMethods`.
	pub Description:&'static str,
	/// Built-in method family.
	pub Shape:Shape::Enum,
}

/// One typed built-in method table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Table {
	/// Ordered built-in method rows.
	pub Rows:&'static [Row],
}

/// The one built-in method row owner.
pub const Const:Table = Table {
	Rows:&[
		Row {
			Name:"api.dispose",
			Description:"Dispose one or more API handles",
			Shape:Shape::Enum::Bridge,
		},
		Row {
			Name:"env.appName",
			Description:"Product name of the host",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.appRoot",
			Description:"Application root path",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.appHost",
			Description:"Application host kind",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.language",
			Description:"Display language",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.machineId",
			Description:"Machine identifier",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.sessionId",
			Description:"Session identifier",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.remoteName",
			Description:"Remote authority name",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.shell",
			Description:"Default shell",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.uiKind",
			Description:"UI kind",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.uriScheme",
			Description:"URI scheme",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.logLevel",
			Description:"Current log level",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.isMac",
			Description:"Whether the host OS is macOS",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.isWindows",
			Description:"Whether the host OS is Windows",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.isLinux",
			Description:"Whether the host OS is Linux",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.isNewAppInstall",
			Description:"Whether this is a new install",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.isTelemetryEnabled",
			Description:"Whether telemetry is enabled",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.isPortable",
			Description:"Whether the app is portable",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.isWeb",
			Description:"Whether this is a web host",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.isMobile",
			Description:"Whether this is a mobile host",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.getEnvVar",
			Description:"Read one environment variable",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.createTelemetryLogger",
			Description:"Create a telemetry logger",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.clipboard.readText",
			Description:"Read the clipboard as text",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"env.clipboard.writeText",
			Description:"Write text to the clipboard",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"env.openExternal",
			Description:"Open a URI externally",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"env.asExternalUri",
			Description:"Resolve a URI for external use",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"commands.executeCommand",
			Description:"Execute a command",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"commands.registerCommand",
			Description:"Register a command",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"commands.registerTextEditorCommand",
			Description:"Register an editor command",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"commands.getCommands",
			Description:"List registered commands",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"extensions.all",
			Description:"All registered extensions",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"extensions.getExtension",
			Description:"One extension by id",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"extensions.onDidChange",
			Description:"Subscribe to extension changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.workspaceFolders",
			Description:"Cached workspace folders",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.asRelativePath",
			Description:"Path relative to the workspace",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.getConfiguration",
			Description:"Configuration section snapshot",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.encode",
			Description:"Encode text to bytes",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.decode",
			Description:"Decode bytes to text",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.fs.readFile",
			Description:"Read a file",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"workspace.fs.writeFile",
			Description:"Write a file",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"workspace.fs.stat",
			Description:"Stat a file",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"workspace.fs.readDirectory",
			Description:"List a directory",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"workspace.fs.createDirectory",
			Description:"Create a directory",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"workspace.fs.delete",
			Description:"Delete a file or directory",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"workspace.fs.rename",
			Description:"Rename a file or directory",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"workspace.fs.copy",
			Description:"Copy a file or directory",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"workspace.findFiles",
			Description:"Find files",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.openTextDocument",
			Description:"Open a text document",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.applyEdit",
			Description:"Apply a workspace edit",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.getWorkspaceFolder",
			Description:"Workspace folder for a URI",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.name",
			Description:"Workspace name",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.rootPath",
			Description:"Workspace root path",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.workspaceFile",
			Description:"Workspace file path",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.isTrusted",
			Description:"Whether the workspace is trusted",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.textDocuments",
			Description:"Open text documents",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.save",
			Description:"Save a document",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.saveAll",
			Description:"Save all documents",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.saveAs",
			Description:"Save a document under a new path",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.openNotebookDocument",
			Description:"Open a notebook document",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.updateWorkspaceFolders",
			Description:"Update workspace folders",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.registerTextDocumentContentProvider",
			Description:"Register a content provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.registerFileSystemProvider",
			Description:"Register a file-system provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.registerNotebookSerializer",
			Description:"Register a notebook serializer",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.registerTaskProvider",
			Description:"Register a task provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.registerTimelineProvider",
			Description:"Register a timeline provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.registerWorkspaceTimelineProvider",
			Description:"Register a workspace timeline provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.createFileSystemWatcher",
			Description:"Create a file-system watcher",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"workspace.onDidChangeTextDocument",
			Description:"Subscribe to text-document changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onDidOpenTextDocument",
			Description:"Subscribe to text-document opens",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onDidCloseTextDocument",
			Description:"Subscribe to text-document closes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onDidSaveTextDocument",
			Description:"Subscribe to text-document saves",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onWillSaveTextDocument",
			Description:"Subscribe to will-save events",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onDidChangeConfiguration",
			Description:"Subscribe to configuration changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onDidChangeWorkspaceFolders",
			Description:"Subscribe to folder changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onDidCreateFiles",
			Description:"Subscribe to file creation",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onDidDeleteFiles",
			Description:"Subscribe to file deletion",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onDidRenameFiles",
			Description:"Subscribe to file renames",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onWillCreateFiles",
			Description:"Subscribe to will-create events",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onWillDeleteFiles",
			Description:"Subscribe to will-delete events",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onWillRenameFiles",
			Description:"Subscribe to will-rename events",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onDidGrantWorkspaceTrust",
			Description:"Subscribe to trust grants",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onDidChangeNotebookDocument",
			Description:"Subscribe to notebook changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onDidOpenNotebookDocument",
			Description:"Subscribe to notebook opens",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onDidCloseNotebookDocument",
			Description:"Subscribe to notebook closes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onDidSaveNotebookDocument",
			Description:"Subscribe to notebook saves",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"workspace.onWillSaveNotebookDocument",
			Description:"Subscribe to will-save notebook events",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.showInformationMessage",
			Description:"Show an information message",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.showWarningMessage",
			Description:"Show a warning message",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.showErrorMessage",
			Description:"Show an error message",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.showQuickPick",
			Description:"Show a quick pick",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.showInputBox",
			Description:"Show an input box",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.showOpenDialog",
			Description:"Show an open dialog",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.showSaveDialog",
			Description:"Show a save dialog",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.showWorkspaceFolderPick",
			Description:"Show a workspace folder picker",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.showTextDocument",
			Description:"Show a text document",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.showNotebookDocument",
			Description:"Show a notebook document",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.createOutputChannel",
			Description:"Create an output channel",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.createTerminal",
			Description:"Create a terminal",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.createWebviewPanel",
			Description:"Create a webview panel",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.createStatusBarItem",
			Description:"Create a status-bar item",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.setStatusBarMessage",
			Description:"Show a status-bar message",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.withProgress",
			Description:"Show progress",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.progress.report",
			Description:"Report progress for a progress handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.progress.end",
			Description:"End a progress handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.outputChannel.append",
			Description:"Append text to an output channel handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.outputChannel.appendLine",
			Description:"Append a line to an output channel handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.outputChannel.show",
			Description:"Show an output channel handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.outputChannel.hide",
			Description:"Hide an output channel handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.outputChannel.clear",
			Description:"Clear an output channel handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.outputChannel.dispose",
			Description:"Dispose an output channel handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.terminal.sendText",
			Description:"Send text to a terminal handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.terminal.show",
			Description:"Show a terminal handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.terminal.hide",
			Description:"Hide a terminal handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.terminal.dispose",
			Description:"Dispose a terminal handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.webviewPanel.postMessage",
			Description:"Post a message to a webview panel handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.webviewPanel.reveal",
			Description:"Reveal a webview panel handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.webviewPanel.dispose",
			Description:"Dispose a webview panel handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.treeView.reveal",
			Description:"Reveal a tree view handle item",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.treeView.dispose",
			Description:"Dispose a tree view handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.quickPick.setItems",
			Description:"Set items on a quick pick handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.quickPick.setActiveItems",
			Description:"Set active items on a quick pick handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.quickPick.show",
			Description:"Show a quick pick handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.quickPick.hide",
			Description:"Hide a quick pick handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.quickPick.accept",
			Description:"Accept a quick pick handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.quickPick.dispose",
			Description:"Dispose a quick pick handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.inputBox.setValue",
			Description:"Set the value of an input box handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.inputBox.show",
			Description:"Show an input box handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.inputBox.hide",
			Description:"Hide an input box handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.inputBox.accept",
			Description:"Accept an input box handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.inputBox.dispose",
			Description:"Dispose an input box handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.statusBarItem.setText",
			Description:"Set the text of a status-bar item handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.statusBarItem.show",
			Description:"Show a status-bar item handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.statusBarItem.hide",
			Description:"Hide a status-bar item handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.statusBarItem.dispose",
			Description:"Dispose a status-bar item handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"languages.diagnosticCollection.set",
			Description:"Set diagnostics on a diagnostic collection handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"languages.diagnosticCollection.delete",
			Description:"Delete diagnostics for a URI",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"languages.diagnosticCollection.clear",
			Description:"Clear a diagnostic collection handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"languages.diagnosticCollection.dispose",
			Description:"Dispose a diagnostic collection handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"env.telemetryLogger.logUsage",
			Description:"Log a usage telemetry event",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"env.telemetryLogger.logError",
			Description:"Log an error telemetry event",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"env.telemetryLogger.dispose",
			Description:"Dispose a telemetry logger handle",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"env.telemetryLogger.onDidChangeLogLevel",
			Description:"Subscribe to log-level changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"env.telemetryLogger.entries",
			Description:"Read recorded telemetry entries",
			Shape:Shape::Enum::Handle,
		},
		Row {
			Name:"window.activeTextEditor",
			Description:"Active text editor",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.visibleTextEditors",
			Description:"Visible text editors",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.state",
			Description:"Window state",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.activeColorTheme",
			Description:"Active color theme",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.activeTerminal",
			Description:"Active terminal",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.terminals",
			Description:"All terminals",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.registerWebviewViewProvider",
			Description:"Register a webview view provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.registerWebviewPanelSerializer",
			Description:"Register a webview serializer",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.registerUriHandler",
			Description:"Register a URI handler",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.registerTreeDataProvider",
			Description:"Register a tree data provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.createTreeView",
			Description:"Create a tree view",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.registerCustomEditorProvider",
			Description:"Register a custom editor provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.registerFileDecorationProvider",
			Description:"Register a file decoration provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.createTextEditorDecorationType",
			Description:"Create a decoration type",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.createQuickPick",
			Description:"Create a quick pick",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.createInputBox",
			Description:"Create an input box",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.registerTerminalProfileProvider",
			Description:"Register a terminal profile provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.registerTerminalLinkProvider",
			Description:"Register a terminal link provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"window.onDidChangeActiveTextEditor",
			Description:"Subscribe to active editor changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidChangeVisibleTextEditors",
			Description:"Subscribe to visible editor changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidChangeTextEditorSelection",
			Description:"Subscribe to selection changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidChangeActiveColorTheme",
			Description:"Subscribe to theme changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidOpenTerminal",
			Description:"Subscribe to terminal opens",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidCloseTerminal",
			Description:"Subscribe to terminal closes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidChangeActiveTerminal",
			Description:"Subscribe to active terminal changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidChangeTerminalState",
			Description:"Subscribe to terminal state changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidChangeTerminalShellIntegration",
			Description:"Subscribe to terminal shell-integration changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidStartTerminalShellExecution",
			Description:"Subscribe to terminal shell-execution starts",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidEndTerminalShellExecution",
			Description:"Subscribe to terminal shell-execution ends",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidChangeTextEditorVisibleRanges",
			Description:"Subscribe to visible-range changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidChangeTextEditorOptions",
			Description:"Subscribe to text-editor option changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidChangeTextEditorViewColumn",
			Description:"Subscribe to view-column changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidChangeWindowState",
			Description:"Subscribe to window state changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidChangeActiveNotebookEditor",
			Description:"Subscribe to active notebook-editor changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidChangeVisibleNotebookEditors",
			Description:"Subscribe to visible notebook-editor changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidChangeNotebookEditorSelection",
			Description:"Subscribe to notebook-editor selection changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"window.onDidChangeNotebookEditorVisibleRanges",
			Description:"Subscribe to notebook-editor visible-range changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"languages.getLanguages",
			Description:"List known languages",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.match",
			Description:"Match a selector against a document",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.createDiagnosticCollection",
			Description:"Create a diagnostic collection",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.setLanguageConfiguration",
			Description:"Set language configuration",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.setTextDocumentLanguage",
			Description:"Set a document language",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.createLanguageStatusItem",
			Description:"Create a language status item",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.onDidChangeDiagnostics",
			Description:"Subscribe to diagnostics changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"languages.registerCompletionItemProvider",
			Description:"Register a completion provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerHoverProvider",
			Description:"Register a hover provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerDefinitionProvider",
			Description:"Register a definition provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerReferenceProvider",
			Description:"Register a reference provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerCodeActionsProvider",
			Description:"Register a code-action provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerDocumentHighlightProvider",
			Description:"Register a highlight provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerDocumentSymbolProvider",
			Description:"Register a symbol provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerWorkspaceSymbolProvider",
			Description:"Register a workspace symbol provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerRenameProvider",
			Description:"Register a rename provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerDocumentFormattingEditProvider",
			Description:"Register a formatting provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerDocumentRangeFormattingEditProvider",
			Description:"Register a range formatting provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerOnTypeFormattingEditProvider",
			Description:"Register an on-type formatting provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerSignatureHelpProvider",
			Description:"Register a signature-help provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerCodeLensProvider",
			Description:"Register a code-lens provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerFoldingRangeProvider",
			Description:"Register a folding-range provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerSelectionRangeProvider",
			Description:"Register a selection-range provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerDocumentSemanticTokensProvider",
			Description:"Register a semantic-tokens provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerDocumentRangeSemanticTokensProvider",
			Description:"Register a range semantic-tokens provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerInlayHintsProvider",
			Description:"Register an inlay-hints provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerTypeHierarchyProvider",
			Description:"Register a type-hierarchy provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerCallHierarchyProvider",
			Description:"Register a call-hierarchy provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerLinkedEditingRangeProvider",
			Description:"Register a linked-editing provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerDeclarationProvider",
			Description:"Register a declaration provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerImplementationProvider",
			Description:"Register an implementation provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerTypeDefinitionProvider",
			Description:"Register a type-definition provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerDocumentLinkProvider",
			Description:"Register a document-link provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerColorProvider",
			Description:"Register a color provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerDocumentDropEditProvider",
			Description:"Register a drop-edit provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerDocumentPasteEditProvider",
			Description:"Register a paste-edit provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerEvaluatableExpressionProvider",
			Description:"Register an evaluatable-expression provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerInlineValuesProvider",
			Description:"Register an inline-values provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerInlineCompletionItemProvider",
			Description:"Register an inline-completion provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerMultiDocumentHighlightProvider",
			Description:"Register a multi-document highlight provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerNewSymbolNamesProvider",
			Description:"Register a new-symbol-names provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"languages.registerStructuralDiffProvider",
			Description:"Register a structural-diff provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"tasks.registerTaskProvider",
			Description:"Register a task provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"tasks.executeTask",
			Description:"Execute a task",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"tasks.fetchTasks",
			Description:"Fetch tasks",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"tasks.taskExecutions",
			Description:"List task executions",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"tasks.onDidStartTask",
			Description:"Subscribe to task starts",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"tasks.onDidEndTask",
			Description:"Subscribe to task ends",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"tasks.onDidStartTaskProcess",
			Description:"Subscribe to task-process starts",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"tasks.onDidEndTaskProcess",
			Description:"Subscribe to task-process ends",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"debug.registerDebugConfigurationProvider",
			Description:"Register a debug provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"debug.registerDebugAdapterDescriptorFactory",
			Description:"Register an adapter factory",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"debug.registerDebugAdapterTrackerFactory",
			Description:"Register a tracker factory",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"debug.startDebugging",
			Description:"Start debugging",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"debug.stopDebugging",
			Description:"Stop debugging",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"debug.activeDebugSession",
			Description:"Active debug session",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"debug.activeDebugConsole",
			Description:"Active debug console",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"debug.activeStackItem",
			Description:"Active stack item",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"debug.breakpoints",
			Description:"Current breakpoints",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"debug.addBreakpoints",
			Description:"Add breakpoints",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"debug.removeBreakpoints",
			Description:"Remove breakpoints",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"debug.asDebugSourceUri",
			Description:"Convert a debug source to a URI",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"debug.onDidStartDebugSession",
			Description:"Subscribe to debug starts",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"debug.onDidTerminateDebugSession",
			Description:"Subscribe to debug ends",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"debug.onDidChangeBreakpoints",
			Description:"Subscribe to breakpoint changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"debug.onDidChangeActiveDebugSession",
			Description:"Subscribe to active debug-session changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"debug.onDidChangeActiveStackItem",
			Description:"Subscribe to active stack-item changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"debug.onDidReceiveDebugSessionCustomEvent",
			Description:"Subscribe to custom debug-session events",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"scm.createSourceControl",
			Description:"Create a source control",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"scm.inputBox",
			Description:"Create an SCM input box",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"comments.createCommentController",
			Description:"Create a comment controller",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"notebooks.registerNotebookSerializer",
			Description:"Register a notebook serializer",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"notebooks.createNotebookController",
			Description:"Create a notebook controller",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"notebooks.createRendererMessaging",
			Description:"Create renderer messaging",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"notebooks.registerNotebookCellStatusBarItemProvider",
			Description:"Register a cell status bar provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"notebooks.createNotebookControllerDetectionTask",
			Description:"Create a controller detection task",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"notebooks.registerKernelSourceActionProvider",
			Description:"Register a kernel source action provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"lm.selectChatModels",
			Description:"Select chat models",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"lm.tools",
			Description:"List language-model tools",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"lm.invokeTool",
			Description:"Invoke a language-model tool",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"lm.onDidChangeChatModels",
			Description:"Subscribe to chat-model changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"lm.registerTool",
			Description:"Register a language-model tool",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"lm.registerMcpServerDefinitionProvider",
			Description:"Register an MCP provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"lm.registerLanguageModelChatProvider",
			Description:"Register a chat model provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"lm.computeEmbeddings",
			Description:"Compute embeddings",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"lm.embeddingModels",
			Description:"List embedding models",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"lm.registerEmbeddingsProvider",
			Description:"Register an embeddings provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"lm.registerToolDefinition",
			Description:"Register a tool definition",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"lm.fileIsIgnored",
			Description:"Whether a file is ignored",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"lm.registerIgnoredFileProvider",
			Description:"Register an ignored-file provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"lm.mcpServerDefinitions",
			Description:"List MCP server definitions",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"lm.onDidChangeMcpServerDefinitions",
			Description:"Subscribe to MCP server definition changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"lm.onDidChangeEmbeddingModels",
			Description:"Subscribe to embedding model changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"lm.onDidChangeChatRequestTools",
			Description:"Subscribe to chat request tool changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"authentication.getSession",
			Description:"Get an authentication session",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"authentication.getAccounts",
			Description:"Get authentication accounts",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"authentication.onDidChangeSessions",
			Description:"Subscribe to session changes",
			Shape:Shape::Enum::Event,
		},
		Row {
			Name:"authentication.registerAuthenticationProvider",
			Description:"Register an auth provider",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"tests.createTestController",
			Description:"Create a test controller",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"chat.createChatParticipant",
			Description:"Create a chat participant",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"l10n.t",
			Description:"Translate a message",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"l10n.bundle",
			Description:"Get the localization bundle",
			Shape:Shape::Enum::Api,
		},
		Row {
			Name:"l10n.uri",
			Description:"Get the bundle URI",
			Shape:Shape::Enum::Api,
		},
	],
};

/// Every built-in method row, in registration order.
pub fn Rows() -> &'static [Row] {
	Const.Rows
}

/// Validate that every row has a name and description and that names are unique.
pub fn Validate(Table:&Table) -> Result<(), String> {
	for (Index, Row) in Table.Rows.iter().enumerate() {
		if Row.Name.trim().is_empty() {
			return Err(format!("built-in method row {Index} has no name"));
		}

		if Row.Description.trim().is_empty() {
			return Err(format!(
				"built-in method `{}` has no description",
				Row.Name
			));
		}

		if Table.Rows[..Index]
			.iter()
			.any(|Other| Other.Name == Row.Name)
		{
			return Err(format!(
				"built-in method `{}` is registered twice",
				Row.Name
			));
		}
	}

	Ok(())
}
