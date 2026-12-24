//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Notebook: notebook events
//!
//! ## Contract
//!
//! - Declares `OnDidChangeNotebookDocument`, `OnDidCloseNotebookDocument`,
//!   `OnDidOpenNotebookDocument`, `OnDidSaveNotebookDocument` and
//!   `OnWillSaveNotebookDocument`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod OnDidChangeNotebookDocument;

pub mod OnDidCloseNotebookDocument;

pub mod OnDidOpenNotebookDocument;

pub mod OnDidSaveNotebookDocument;

pub mod OnWillSaveNotebookDocument;
