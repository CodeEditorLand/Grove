//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Documents: document accessors
//!
//! ## Contract
//!
//! - Declares `OpenNotebookDocument`, `OpenTextDocument`, `PrimeTextDocuments`,
//!   `TextDocuments` and `TextDocumentsAsync`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod OpenNotebookDocument;

pub mod OpenTextDocument;

pub mod PrimeTextDocuments;

pub mod TextDocuments;

pub mod TextDocumentsAsync;
