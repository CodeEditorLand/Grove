//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Table: ordered typed dispatch table
//!
//! ## Contract
//!
//! - `Const: &[Entry::Struct]`: all 268 original built-in arms in their original source order
//!   (`283` method patterns in original order); each entry carries one arm's
//!   ordered patterns and its one-arm handler leaf. The first matching entry is
//!   the original `match method` arm, so arm order, multi-pattern arms and the
//!   not-dispatched fallthrough stay byte-behaviorally exact.
//!
//! ## Limits
//!
//! - Static table data only; lookup lives in `DispatchBuiltin::Fn`.

/// Every original built-in arm row in original source order.
pub(in crate::Host::Runtime::APIBridge) const Const: &[super::Entry::Struct] = &[
	super::Entry::Struct {
		Patterns: &["api.dispose"],

		Handler: super::Api::Dispose::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.appName"],

		Handler: super::Env::AppName::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.appRoot"],

		Handler: super::Env::AppRoot::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.appHost"],

		Handler: super::Env::AppHost::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.language"],

		Handler: super::Env::Language::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.machineId"],

		Handler: super::Env::MachineId::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.sessionId"],

		Handler: super::Env::SessionId::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.remoteName"],

		Handler: super::Env::RemoteName::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.shell"],

		Handler: super::Env::Shell::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.uiKind"],

		Handler: super::Env::UiKind::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.uriScheme"],

		Handler: super::Env::UriScheme::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.logLevel"],

		Handler: super::Env::LogLevel::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.isMac"],

		Handler: super::Env::IsMac::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.isWindows"],

		Handler: super::Env::IsWindows::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.isLinux"],

		Handler: super::Env::IsLinux::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.isNewAppInstall"],

		Handler: super::Env::IsNewAppInstall::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.isTelemetryEnabled"],

		Handler: super::Env::IsTelemetryEnabled::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.isPortable"],

		Handler: super::Env::IsPortable::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.isWeb"],

		Handler: super::Env::IsWeb::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.isMobile"],

		Handler: super::Env::IsMobile::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.getEnvVar"],

		Handler: super::Env::GetEnvVar::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.createTelemetryLogger"],

		Handler: super::Env::CreateTelemetryLogger::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.clipboard.readText"],

		Handler: super::Env::ClipboardReadText::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.clipboard.writeText"],

		Handler: super::Env::ClipboardWriteText::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.openExternal"],

		Handler: super::Env::OpenExternal::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.asExternalUri"],

		Handler: super::Env::AsExternalUri::Fn,
	},

	super::Entry::Struct {
		Patterns: &["commands.getCommands"],

		Handler: super::Commands::GetCommands::Fn,
	},

	super::Entry::Struct {
		Patterns: &["commands.registerCommand"],

		Handler: super::Commands::RegisterCommand::Fn,
	},

	super::Entry::Struct {
		Patterns: &["commands.registerTextEditorCommand"],

		Handler: super::Commands::RegisterTextEditorCommand::Fn,
	},

	super::Entry::Struct {
		Patterns: &["commands.executeCommand"],

		Handler: super::Commands::ExecuteCommand::Fn,
	},

	super::Entry::Struct {
		Patterns: &["extensions.all"],

		Handler: super::Extensions::All::Fn,
	},

	super::Entry::Struct {
		Patterns: &["extensions.getExtension"],

		Handler: super::Extensions::GetExtension::Fn,
	},

	super::Entry::Struct {
		Patterns: &["extensions.onDidChange"],

		Handler: super::Extensions::OnDidChange::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.workspaceFolders"],

		Handler: super::Workspace::WorkspaceFolders::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.asRelativePath"],

		Handler: super::Workspace::AsRelativePath::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.getConfiguration"],

		Handler: super::Workspace::GetConfiguration::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.encode"],

		Handler: super::Workspace::Encode::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.decode"],

		Handler: super::Workspace::Decode::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.fs.readFile"],

		Handler: super::Workspace::FsReadFile::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.fs.writeFile"],

		Handler: super::Workspace::FsWriteFile::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.fs.stat"],

		Handler: super::Workspace::FsStat::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.fs.readDirectory"],

		Handler: super::Workspace::FsReadDirectory::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.fs.createDirectory"],

		Handler: super::Workspace::FsCreateDirectory::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.fs.delete"],

		Handler: super::Workspace::FsDelete::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.fs.rename"],

		Handler: super::Workspace::FsRename::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.fs.copy"],

		Handler: super::Workspace::FsCopy::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.findFiles"],

		Handler: super::Workspace::FindFiles::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.openTextDocument"],

		Handler: super::Workspace::OpenTextDocument::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.applyEdit"],

		Handler: super::Workspace::ApplyEdit::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.getWorkspaceFolder"],

		Handler: super::Workspace::GetWorkspaceFolder::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.name"],

		Handler: super::Workspace::Name::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.rootPath"],

		Handler: super::Workspace::RootPath::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.workspaceFile"],

		Handler: super::Workspace::WorkspaceFile::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.isTrusted"],

		Handler: super::Workspace::IsTrusted::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.textDocuments"],

		Handler: super::Workspace::TextDocuments::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.save"],

		Handler: super::Workspace::Save::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.saveAll"],

		Handler: super::Workspace::SaveAll::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.saveAs"],

		Handler: super::Workspace::SaveAs::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.openNotebookDocument"],

		Handler: super::Workspace::OpenNotebookDocument::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.updateWorkspaceFolders"],

		Handler: super::Workspace::UpdateWorkspaceFolders::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.registerTextDocumentContentProvider"],

		Handler: super::Workspace::RegisterTextDocumentContentProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.registerFileSystemProvider"],

		Handler: super::Workspace::RegisterFileSystemProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.registerNotebookSerializer"],

		Handler: super::Workspace::RegisterNotebookSerializer::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.registerTaskProvider"],

		Handler: super::Workspace::RegisterTaskProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.registerTimelineProvider"],

		Handler: super::Workspace::RegisterTimelineProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.registerWorkspaceTimelineProvider"],

		Handler: super::Workspace::RegisterWorkspaceTimelineProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.createFileSystemWatcher"],

		Handler: super::Workspace::CreateFileSystemWatcher::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onDidChangeTextDocument"],

		Handler: super::Workspace::OnDidChangeTextDocument::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onDidOpenTextDocument"],

		Handler: super::Workspace::OnDidOpenTextDocument::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onDidCloseTextDocument"],

		Handler: super::Workspace::OnDidCloseTextDocument::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onDidSaveTextDocument"],

		Handler: super::Workspace::OnDidSaveTextDocument::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onWillSaveTextDocument"],

		Handler: super::Workspace::OnWillSaveTextDocument::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onDidChangeConfiguration"],

		Handler: super::Workspace::OnDidChangeConfiguration::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onDidChangeWorkspaceFolders"],

		Handler: super::Workspace::OnDidChangeWorkspaceFolders::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onDidCreateFiles"],

		Handler: super::Workspace::OnDidCreateFiles::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onDidDeleteFiles"],

		Handler: super::Workspace::OnDidDeleteFiles::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onDidRenameFiles"],

		Handler: super::Workspace::OnDidRenameFiles::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onWillCreateFiles"],

		Handler: super::Workspace::OnWillCreateFiles::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onWillDeleteFiles"],

		Handler: super::Workspace::OnWillDeleteFiles::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onWillRenameFiles"],

		Handler: super::Workspace::OnWillRenameFiles::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onDidGrantWorkspaceTrust"],

		Handler: super::Workspace::OnDidGrantWorkspaceTrust::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onDidChangeNotebookDocument"],

		Handler: super::Workspace::OnDidChangeNotebookDocument::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onDidOpenNotebookDocument"],

		Handler: super::Workspace::OnDidOpenNotebookDocument::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onDidCloseNotebookDocument"],

		Handler: super::Workspace::OnDidCloseNotebookDocument::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onDidSaveNotebookDocument"],

		Handler: super::Workspace::OnDidSaveNotebookDocument::Fn,
	},

	super::Entry::Struct {
		Patterns: &["workspace.onWillSaveNotebookDocument"],

		Handler: super::Workspace::OnWillSaveNotebookDocument::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.showInformationMessage"],

		Handler: super::Window::ShowInformationMessage::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.showWarningMessage"],

		Handler: super::Window::ShowWarningMessage::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.showErrorMessage"],

		Handler: super::Window::ShowErrorMessage::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.showQuickPick"],

		Handler: super::Window::ShowQuickPick::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.showInputBox"],

		Handler: super::Window::ShowInputBox::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.showOpenDialog"],

		Handler: super::Window::ShowOpenDialog::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.showSaveDialog"],

		Handler: super::Window::ShowSaveDialog::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.showWorkspaceFolderPick"],

		Handler: super::Window::ShowWorkspaceFolderPick::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.showTextDocument"],

		Handler: super::Window::ShowTextDocument::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.showNotebookDocument"],

		Handler: super::Window::ShowNotebookDocument::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.createOutputChannel"],

		Handler: super::Window::CreateOutputChannel::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.createTerminal"],

		Handler: super::Window::CreateTerminal::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.createWebviewPanel"],

		Handler: super::Window::CreateWebviewPanel::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.createStatusBarItem"],

		Handler: super::Window::CreateStatusBarItem::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.setStatusBarMessage"],

		Handler: super::Window::SetStatusBarMessage::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.withProgress"],

		Handler: super::Window::WithProgress::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.progress.report"],

		Handler: super::Window::ProgressReport::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.progress.end"],

		Handler: super::Window::ProgressEnd::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.outputChannel.append", "window.outputChannel.appendLine"],

		Handler: super::Window::OutputChannelAppend::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.outputChannel.show", "window.outputChannel.hide", "window.outputChannel.clear"],

		Handler: super::Window::OutputChannelShow::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.outputChannel.dispose", "window.terminal.dispose", "window.webviewPanel.dispose", "window.treeView.dispose", "window.quickPick.dispose", "window.inputBox.dispose", "window.statusBarItem.dispose", "languages.diagnosticCollection.dispose", "env.telemetryLogger.dispose"],

		Handler: super::Window::OutputChannelDispose::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.terminal.sendText"],

		Handler: super::Window::TerminalSendText::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.terminal.show", "window.terminal.hide"],

		Handler: super::Window::TerminalShow::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.webviewPanel.postMessage"],

		Handler: super::Window::WebviewPanelPostMessage::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.webviewPanel.reveal"],

		Handler: super::Window::WebviewPanelReveal::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.treeView.reveal"],

		Handler: super::Window::TreeViewReveal::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.quickPick.setItems", "window.quickPick.setActiveItems"],

		Handler: super::Window::QuickPickSetItems::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.quickPick.show"],

		Handler: super::Window::QuickPickShow::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.quickPick.hide"],

		Handler: super::Window::QuickPickHide::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.quickPick.accept"],

		Handler: super::Window::QuickPickAccept::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.inputBox.setValue"],

		Handler: super::Window::InputBoxSetValue::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.inputBox.show"],

		Handler: super::Window::InputBoxShow::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.inputBox.hide"],

		Handler: super::Window::InputBoxHide::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.inputBox.accept"],

		Handler: super::Window::InputBoxAccept::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.statusBarItem.setText"],

		Handler: super::Window::StatusBarItemSetText::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.statusBarItem.show", "window.statusBarItem.hide"],

		Handler: super::Window::StatusBarItemShow::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.diagnosticCollection.set"],

		Handler: super::Languages::DiagnosticCollectionSet::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.diagnosticCollection.delete"],

		Handler: super::Languages::DiagnosticCollectionDelete::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.diagnosticCollection.clear"],

		Handler: super::Languages::DiagnosticCollectionClear::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.telemetryLogger.logUsage", "env.telemetryLogger.logError"],

		Handler: super::Env::TelemetryLoggerLogUsage::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.telemetryLogger.entries"],

		Handler: super::Env::TelemetryLoggerEntries::Fn,
	},

	super::Entry::Struct {
		Patterns: &["env.telemetryLogger.onDidChangeLogLevel"],

		Handler: super::Env::TelemetryLoggerOnDidChangeLogLevel::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.activeTextEditor"],

		Handler: super::Window::ActiveTextEditor::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.visibleTextEditors"],

		Handler: super::Window::VisibleTextEditors::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.state"],

		Handler: super::Window::State::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.activeColorTheme"],

		Handler: super::Window::ActiveColorTheme::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.activeTerminal"],

		Handler: super::Window::ActiveTerminal::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.terminals"],

		Handler: super::Window::Terminals::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.registerWebviewViewProvider"],

		Handler: super::Window::RegisterWebviewViewProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.registerWebviewPanelSerializer"],

		Handler: super::Window::RegisterWebviewPanelSerializer::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.registerUriHandler"],

		Handler: super::Window::RegisterUriHandler::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.registerTreeDataProvider"],

		Handler: super::Window::RegisterTreeDataProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.createTreeView"],

		Handler: super::Window::CreateTreeView::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.registerCustomEditorProvider"],

		Handler: super::Window::RegisterCustomEditorProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.registerFileDecorationProvider"],

		Handler: super::Window::RegisterFileDecorationProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.createTextEditorDecorationType"],

		Handler: super::Window::CreateTextEditorDecorationType::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.createQuickPick"],

		Handler: super::Window::CreateQuickPick::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.createInputBox"],

		Handler: super::Window::CreateInputBox::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.registerTerminalProfileProvider"],

		Handler: super::Window::RegisterTerminalProfileProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.registerTerminalLinkProvider"],

		Handler: super::Window::RegisterTerminalLinkProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidChangeActiveTextEditor"],

		Handler: super::Window::OnDidChangeActiveTextEditor::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidChangeVisibleTextEditors"],

		Handler: super::Window::OnDidChangeVisibleTextEditors::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidChangeTextEditorSelection"],

		Handler: super::Window::OnDidChangeTextEditorSelection::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidChangeActiveColorTheme"],

		Handler: super::Window::OnDidChangeActiveColorTheme::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidOpenTerminal"],

		Handler: super::Window::OnDidOpenTerminal::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidCloseTerminal"],

		Handler: super::Window::OnDidCloseTerminal::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidChangeActiveTerminal"],

		Handler: super::Window::OnDidChangeActiveTerminal::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidChangeTerminalState"],

		Handler: super::Window::OnDidChangeTerminalState::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidChangeTerminalShellIntegration"],

		Handler: super::Window::OnDidChangeTerminalShellIntegration::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidStartTerminalShellExecution"],

		Handler: super::Window::OnDidStartTerminalShellExecution::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidEndTerminalShellExecution"],

		Handler: super::Window::OnDidEndTerminalShellExecution::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidChangeTextEditorVisibleRanges"],

		Handler: super::Window::OnDidChangeTextEditorVisibleRanges::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidChangeTextEditorOptions"],

		Handler: super::Window::OnDidChangeTextEditorOptions::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidChangeTextEditorViewColumn"],

		Handler: super::Window::OnDidChangeTextEditorViewColumn::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidChangeWindowState"],

		Handler: super::Window::OnDidChangeWindowState::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidChangeActiveNotebookEditor"],

		Handler: super::Window::OnDidChangeActiveNotebookEditor::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidChangeVisibleNotebookEditors"],

		Handler: super::Window::OnDidChangeVisibleNotebookEditors::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidChangeNotebookEditorSelection"],

		Handler: super::Window::OnDidChangeNotebookEditorSelection::Fn,
	},

	super::Entry::Struct {
		Patterns: &["window.onDidChangeNotebookEditorVisibleRanges"],

		Handler: super::Window::OnDidChangeNotebookEditorVisibleRanges::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.getLanguages"],

		Handler: super::Languages::GetLanguages::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.match"],

		Handler: super::Languages::Match::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.createDiagnosticCollection"],

		Handler: super::Languages::CreateDiagnosticCollection::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.setLanguageConfiguration"],

		Handler: super::Languages::SetLanguageConfiguration::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.setTextDocumentLanguage"],

		Handler: super::Languages::SetTextDocumentLanguage::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.createLanguageStatusItem"],

		Handler: super::Languages::CreateLanguageStatusItem::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.onDidChangeDiagnostics"],

		Handler: super::Languages::OnDidChangeDiagnostics::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerCompletionItemProvider"],

		Handler: super::Languages::RegisterCompletionItemProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerHoverProvider"],

		Handler: super::Languages::RegisterHoverProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerDefinitionProvider"],

		Handler: super::Languages::RegisterDefinitionProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerReferenceProvider"],

		Handler: super::Languages::RegisterReferenceProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerCodeActionsProvider"],

		Handler: super::Languages::RegisterCodeActionsProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerDocumentHighlightProvider"],

		Handler: super::Languages::RegisterDocumentHighlightProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerDocumentSymbolProvider"],

		Handler: super::Languages::RegisterDocumentSymbolProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerWorkspaceSymbolProvider"],

		Handler: super::Languages::RegisterWorkspaceSymbolProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerRenameProvider"],

		Handler: super::Languages::RegisterRenameProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerDocumentFormattingEditProvider"],

		Handler: super::Languages::RegisterDocumentFormattingEditProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerDocumentRangeFormattingEditProvider"],

		Handler: super::Languages::RegisterDocumentRangeFormattingEditProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerOnTypeFormattingEditProvider"],

		Handler: super::Languages::RegisterOnTypeFormattingEditProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerSignatureHelpProvider"],

		Handler: super::Languages::RegisterSignatureHelpProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerCodeLensProvider"],

		Handler: super::Languages::RegisterCodeLensProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerFoldingRangeProvider"],

		Handler: super::Languages::RegisterFoldingRangeProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerSelectionRangeProvider"],

		Handler: super::Languages::RegisterSelectionRangeProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerDocumentSemanticTokensProvider"],

		Handler: super::Languages::RegisterDocumentSemanticTokensProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerDocumentRangeSemanticTokensProvider"],

		Handler: super::Languages::RegisterDocumentRangeSemanticTokensProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerInlayHintsProvider"],

		Handler: super::Languages::RegisterInlayHintsProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerTypeHierarchyProvider"],

		Handler: super::Languages::RegisterTypeHierarchyProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerCallHierarchyProvider"],

		Handler: super::Languages::RegisterCallHierarchyProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerLinkedEditingRangeProvider"],

		Handler: super::Languages::RegisterLinkedEditingRangeProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerDeclarationProvider"],

		Handler: super::Languages::RegisterDeclarationProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerImplementationProvider"],

		Handler: super::Languages::RegisterImplementationProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerTypeDefinitionProvider"],

		Handler: super::Languages::RegisterTypeDefinitionProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerDocumentLinkProvider"],

		Handler: super::Languages::RegisterDocumentLinkProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerColorProvider"],

		Handler: super::Languages::RegisterColorProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerDocumentDropEditProvider"],

		Handler: super::Languages::RegisterDocumentDropEditProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerDocumentPasteEditProvider"],

		Handler: super::Languages::RegisterDocumentPasteEditProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerEvaluatableExpressionProvider"],

		Handler: super::Languages::RegisterEvaluatableExpressionProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerInlineValuesProvider"],

		Handler: super::Languages::RegisterInlineValuesProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerInlineCompletionItemProvider"],

		Handler: super::Languages::RegisterInlineCompletionItemProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerMultiDocumentHighlightProvider"],

		Handler: super::Languages::RegisterMultiDocumentHighlightProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerNewSymbolNamesProvider"],

		Handler: super::Languages::RegisterNewSymbolNamesProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["languages.registerStructuralDiffProvider"],

		Handler: super::Languages::RegisterStructuralDiffProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["tasks.registerTaskProvider"],

		Handler: super::Tasks::RegisterTaskProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["tasks.executeTask"],

		Handler: super::Tasks::ExecuteTask::Fn,
	},

	super::Entry::Struct {
		Patterns: &["tasks.fetchTasks"],

		Handler: super::Tasks::FetchTasks::Fn,
	},

	super::Entry::Struct {
		Patterns: &["tasks.taskExecutions"],

		Handler: super::Tasks::TaskExecutions::Fn,
	},

	super::Entry::Struct {
		Patterns: &["tasks.onDidStartTask"],

		Handler: super::Tasks::OnDidStartTask::Fn,
	},

	super::Entry::Struct {
		Patterns: &["tasks.onDidEndTask"],

		Handler: super::Tasks::OnDidEndTask::Fn,
	},

	super::Entry::Struct {
		Patterns: &["tasks.onDidStartTaskProcess"],

		Handler: super::Tasks::OnDidStartTaskProcess::Fn,
	},

	super::Entry::Struct {
		Patterns: &["tasks.onDidEndTaskProcess"],

		Handler: super::Tasks::OnDidEndTaskProcess::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.registerDebugConfigurationProvider"],

		Handler: super::Debug::RegisterDebugConfigurationProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.registerDebugAdapterDescriptorFactory"],

		Handler: super::Debug::RegisterDebugAdapterDescriptorFactory::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.registerDebugAdapterTrackerFactory"],

		Handler: super::Debug::RegisterDebugAdapterTrackerFactory::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.startDebugging"],

		Handler: super::Debug::StartDebugging::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.stopDebugging"],

		Handler: super::Debug::StopDebugging::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.activeDebugSession"],

		Handler: super::Debug::ActiveDebugSession::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.activeDebugConsole"],

		Handler: super::Debug::ActiveDebugConsole::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.activeStackItem"],

		Handler: super::Debug::ActiveStackItem::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.breakpoints"],

		Handler: super::Debug::Breakpoints::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.addBreakpoints"],

		Handler: super::Debug::AddBreakpoints::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.removeBreakpoints"],

		Handler: super::Debug::RemoveBreakpoints::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.asDebugSourceUri"],

		Handler: super::Debug::AsDebugSourceUri::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.onDidStartDebugSession"],

		Handler: super::Debug::OnDidStartDebugSession::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.onDidTerminateDebugSession"],

		Handler: super::Debug::OnDidTerminateDebugSession::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.onDidChangeBreakpoints"],

		Handler: super::Debug::OnDidChangeBreakpoints::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.onDidChangeActiveDebugSession"],

		Handler: super::Debug::OnDidChangeActiveDebugSession::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.onDidChangeActiveStackItem"],

		Handler: super::Debug::OnDidChangeActiveStackItem::Fn,
	},

	super::Entry::Struct {
		Patterns: &["debug.onDidReceiveDebugSessionCustomEvent"],

		Handler: super::Debug::OnDidReceiveDebugSessionCustomEvent::Fn,
	},

	super::Entry::Struct {
		Patterns: &["scm.createSourceControl"],

		Handler: super::Scm::CreateSourceControl::Fn,
	},

	super::Entry::Struct {
		Patterns: &["scm.inputBox"],

		Handler: super::Scm::InputBox::Fn,
	},

	super::Entry::Struct {
		Patterns: &["comments.createCommentController"],

		Handler: super::Comments::CreateCommentController::Fn,
	},

	super::Entry::Struct {
		Patterns: &["notebooks.registerNotebookSerializer"],

		Handler: super::Notebooks::RegisterNotebookSerializer::Fn,
	},

	super::Entry::Struct {
		Patterns: &["notebooks.createNotebookController"],

		Handler: super::Notebooks::CreateNotebookController::Fn,
	},

	super::Entry::Struct {
		Patterns: &["notebooks.createRendererMessaging"],

		Handler: super::Notebooks::CreateRendererMessaging::Fn,
	},

	super::Entry::Struct {
		Patterns: &["notebooks.registerNotebookCellStatusBarItemProvider"],

		Handler: super::Notebooks::RegisterNotebookCellStatusBarItemProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["notebooks.createNotebookControllerDetectionTask"],

		Handler: super::Notebooks::CreateNotebookControllerDetectionTask::Fn,
	},

	super::Entry::Struct {
		Patterns: &["notebooks.registerKernelSourceActionProvider"],

		Handler: super::Notebooks::RegisterKernelSourceActionProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.selectChatModels"],

		Handler: super::Lm::SelectChatModels::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.tools"],

		Handler: super::Lm::Tools::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.invokeTool"],

		Handler: super::Lm::InvokeTool::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.onDidChangeChatModels"],

		Handler: super::Lm::OnDidChangeChatModels::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.registerTool"],

		Handler: super::Lm::RegisterTool::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.registerMcpServerDefinitionProvider"],

		Handler: super::Lm::RegisterMcpServerDefinitionProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.registerLanguageModelChatProvider"],

		Handler: super::Lm::RegisterLanguageModelChatProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.computeEmbeddings"],

		Handler: super::Lm::ComputeEmbeddings::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.embeddingModels"],

		Handler: super::Lm::EmbeddingModels::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.registerEmbeddingsProvider"],

		Handler: super::Lm::RegisterEmbeddingsProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.registerToolDefinition"],

		Handler: super::Lm::RegisterToolDefinition::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.fileIsIgnored"],

		Handler: super::Lm::FileIsIgnored::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.registerIgnoredFileProvider"],

		Handler: super::Lm::RegisterIgnoredFileProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.mcpServerDefinitions"],

		Handler: super::Lm::McpServerDefinitions::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.onDidChangeMcpServerDefinitions"],

		Handler: super::Lm::OnDidChangeMcpServerDefinitions::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.onDidChangeEmbeddingModels"],

		Handler: super::Lm::OnDidChangeEmbeddingModels::Fn,
	},

	super::Entry::Struct {
		Patterns: &["lm.onDidChangeChatRequestTools"],

		Handler: super::Lm::OnDidChangeChatRequestTools::Fn,
	},

	super::Entry::Struct {
		Patterns: &["authentication.getSession"],

		Handler: super::Authentication::GetSession::Fn,
	},

	super::Entry::Struct {
		Patterns: &["authentication.getAccounts"],

		Handler: super::Authentication::GetAccounts::Fn,
	},

	super::Entry::Struct {
		Patterns: &["authentication.onDidChangeSessions"],

		Handler: super::Authentication::OnDidChangeSessions::Fn,
	},

	super::Entry::Struct {
		Patterns: &["authentication.registerAuthenticationProvider"],

		Handler: super::Authentication::RegisterAuthenticationProvider::Fn,
	},

	super::Entry::Struct {
		Patterns: &["tests.createTestController"],

		Handler: super::Tests::CreateTestController::Fn,
	},

	super::Entry::Struct {
		Patterns: &["chat.createChatParticipant"],

		Handler: super::Chat::CreateChatParticipant::Fn,
	},

	super::Entry::Struct {
		Patterns: &["l10n.t"],

		Handler: super::L10n::T::Fn,
	},

	super::Entry::Struct {
		Patterns: &["l10n.bundle"],

		Handler: super::L10n::Bundle::Fn,
	},

	super::Entry::Struct {
		Patterns: &["l10n.uri"],

		Handler: super::L10n::Uri::Fn,
	},

];
