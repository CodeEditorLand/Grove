//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Window: Window built-in dispatch arm leaves
//!
//! ## Contract
//!
//! - Declares the one-arm dispatch leaves in the `Window` family; each child owns one
//!   original `DispatchBuiltin` method arm through its nameless `Fn`.
//! - `MUST NOT` define dispatch here; each leaf owns one arm.
//!
//! ## Limits
//!
//! - Declaration-only category router.

pub mod ShowInformationMessage;
pub mod ShowWarningMessage;
pub mod ShowErrorMessage;
pub mod ShowQuickPick;
pub mod ShowInputBox;
pub mod ShowOpenDialog;
pub mod ShowSaveDialog;
pub mod ShowWorkspaceFolderPick;
pub mod ShowTextDocument;
pub mod ShowNotebookDocument;
pub mod CreateOutputChannel;
pub mod CreateTerminal;
pub mod CreateWebviewPanel;
pub mod CreateStatusBarItem;
pub mod SetStatusBarMessage;
pub mod WithProgress;
pub mod ProgressReport;
pub mod ProgressEnd;
pub mod OutputChannelAppend;
pub mod OutputChannelShow;
pub mod OutputChannelDispose;
pub mod TerminalSendText;
pub mod TerminalShow;
pub mod WebviewPanelPostMessage;
pub mod WebviewPanelReveal;
pub mod TreeViewReveal;
pub mod QuickPickSetItems;
pub mod QuickPickShow;
pub mod QuickPickHide;
pub mod QuickPickAccept;
pub mod InputBoxSetValue;
pub mod InputBoxShow;
pub mod InputBoxHide;
pub mod InputBoxAccept;
pub mod StatusBarItemSetText;
pub mod StatusBarItemShow;
pub mod ActiveTextEditor;
pub mod VisibleTextEditors;
pub mod State;
pub mod ActiveColorTheme;
pub mod ActiveTerminal;
pub mod Terminals;
pub mod RegisterWebviewViewProvider;
pub mod RegisterWebviewPanelSerializer;
pub mod RegisterUriHandler;
pub mod RegisterTreeDataProvider;
pub mod CreateTreeView;
pub mod RegisterCustomEditorProvider;
pub mod RegisterFileDecorationProvider;
pub mod CreateTextEditorDecorationType;
pub mod CreateQuickPick;
pub mod CreateInputBox;
pub mod RegisterTerminalProfileProvider;
pub mod RegisterTerminalLinkProvider;
pub mod OnDidChangeActiveTextEditor;
pub mod OnDidChangeVisibleTextEditors;
pub mod OnDidChangeTextEditorSelection;
pub mod OnDidChangeActiveColorTheme;
pub mod OnDidOpenTerminal;
pub mod OnDidCloseTerminal;
pub mod OnDidChangeActiveTerminal;
pub mod OnDidChangeTerminalState;
pub mod OnDidChangeTerminalShellIntegration;
pub mod OnDidStartTerminalShellExecution;
pub mod OnDidEndTerminalShellExecution;
pub mod OnDidChangeTextEditorVisibleRanges;
pub mod OnDidChangeTextEditorOptions;
pub mod OnDidChangeTextEditorViewColumn;
pub mod OnDidChangeWindowState;
pub mod OnDidChangeActiveNotebookEditor;
pub mod OnDidChangeVisibleNotebookEditors;
pub mod OnDidChangeNotebookEditorSelection;
pub mod OnDidChangeNotebookEditorVisibleRanges;
