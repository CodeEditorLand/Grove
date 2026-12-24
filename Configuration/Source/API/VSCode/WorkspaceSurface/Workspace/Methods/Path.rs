//! # VSCode::WorkspaceSurface::Workspace::Methods::Path: folder path helpers
//!
//! ## Contract
//!
//! - Declares `AsRelativePath`, `FolderRoot` and `StripURI`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod AsRelativePath;

pub mod FolderRoot;

pub mod StripURI;
