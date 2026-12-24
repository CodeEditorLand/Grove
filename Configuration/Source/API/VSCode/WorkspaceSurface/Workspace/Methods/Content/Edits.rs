//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Edits: file search and edits
//!
//! ## Contract
//!
//! - Declares `ApplyEdit`, `FindFiles`, `MarkDocumentsSaved`, `Save`, `SaveAll`
//!   and `SaveAs`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod ApplyEdit;

pub mod FindFiles;

pub mod MarkDocumentsSaved;

pub mod Save;

pub mod SaveAll;

pub mod SaveAs;
