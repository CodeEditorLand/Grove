//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Document: document events
//!
//! ## Contract
//!
//! - Declares `OnDidChangeConfiguration`, `OnDidChangeTextDocument`,
//!   `OnDidCloseTextDocument`, `OnDidOpenTextDocument`, `OnDidSaveTextDocument`
//!   and `OnWillSaveTextDocument`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod OnDidChangeConfiguration;

pub mod OnDidChangeTextDocument;

pub mod OnDidCloseTextDocument;

pub mod OnDidOpenTextDocument;

pub mod OnDidSaveTextDocument;

pub mod OnWillSaveTextDocument;
