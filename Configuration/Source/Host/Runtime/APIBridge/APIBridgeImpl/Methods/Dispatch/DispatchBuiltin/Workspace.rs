//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Workspace: Workspace built-in dispatch arm leaves
//!
//! ## Contract
//!
//! - Declares the one-arm dispatch leaves in the `Workspace` family; each child owns one
//!   original `DispatchBuiltin` method arm through its nameless `Fn`.
//! - `MUST NOT` define dispatch here; each leaf owns one arm.
//!
//! ## Limits
//!
//! - Declaration-only category router.

pub mod WorkspaceFolders;
pub mod AsRelativePath;
pub mod GetConfiguration;
pub mod Encode;
pub mod Decode;
pub mod FsReadFile;
pub mod FsWriteFile;
pub mod FsStat;
pub mod FsReadDirectory;
pub mod FsCreateDirectory;
pub mod FsDelete;
pub mod FsRename;
pub mod FsCopy;
pub mod FindFiles;
pub mod OpenTextDocument;
pub mod ApplyEdit;
pub mod GetWorkspaceFolder;
pub mod Name;
pub mod RootPath;
pub mod WorkspaceFile;
pub mod IsTrusted;
pub mod TextDocuments;
pub mod Save;
pub mod SaveAll;
pub mod SaveAs;
pub mod OpenNotebookDocument;
pub mod UpdateWorkspaceFolders;
pub mod RegisterTextDocumentContentProvider;
pub mod RegisterFileSystemProvider;
pub mod RegisterNotebookSerializer;
pub mod RegisterTaskProvider;
pub mod RegisterTimelineProvider;
pub mod RegisterWorkspaceTimelineProvider;
pub mod CreateFileSystemWatcher;
pub mod OnDidChangeTextDocument;
pub mod OnDidOpenTextDocument;
pub mod OnDidCloseTextDocument;
pub mod OnDidSaveTextDocument;
pub mod OnWillSaveTextDocument;
pub mod OnDidChangeConfiguration;
pub mod OnDidChangeWorkspaceFolders;
pub mod OnDidCreateFiles;
pub mod OnDidDeleteFiles;
pub mod OnDidRenameFiles;
pub mod OnWillCreateFiles;
pub mod OnWillDeleteFiles;
pub mod OnWillRenameFiles;
pub mod OnDidGrantWorkspaceTrust;
pub mod OnDidChangeNotebookDocument;
pub mod OnDidOpenNotebookDocument;
pub mod OnDidCloseNotebookDocument;
pub mod OnDidSaveNotebookDocument;
pub mod OnWillSaveNotebookDocument;
