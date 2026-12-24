//! # VSCode::WorkspaceSurface::Workspace::Methods::Content: documents, edits and encoding
//!
//! ## Contract
//!
//! - Declares `Documents`, `Edits` and `Encoding`.
//! - `MUST NOT` define a method in this file; each child category owns them.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Documents;

pub mod Edits;

pub mod Encoding;
