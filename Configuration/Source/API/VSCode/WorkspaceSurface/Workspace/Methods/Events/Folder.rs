//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Folder: folder and file events
//!
//! ## Contract
//!
//! - Declares `OnDidChangeWorkspaceFolders`, `OnDidCreateFiles`,
//!   `OnDidDeleteFiles`, `OnDidGrantWorkspaceTrust`, `OnDidRenameFiles`,
//!   `OnWillCreateFiles`, `OnWillDeleteFiles` and `OnWillRenameFiles`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod OnDidChangeWorkspaceFolders;

pub mod OnDidCreateFiles;

pub mod OnDidDeleteFiles;

pub mod OnDidGrantWorkspaceTrust;

pub mod OnDidRenameFiles;

pub mod OnWillCreateFiles;

pub mod OnWillDeleteFiles;

pub mod OnWillRenameFiles;
