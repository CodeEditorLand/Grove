//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Folders: folder cache
//!
//! ## Contract
//!
//! - Declares `GetWorkspaceFolder`, `Prime`, `UpdateWorkspaceFolders`,
//!   `WorkspaceFolders` and `WorkspaceFoldersAsync`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod GetWorkspaceFolder;

pub mod Prime;

pub mod UpdateWorkspaceFolders;

pub mod WorkspaceFolders;

pub mod WorkspaceFoldersAsync;
