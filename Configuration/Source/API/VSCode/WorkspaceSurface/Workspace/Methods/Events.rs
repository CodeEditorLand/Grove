//! # VSCode::WorkspaceSurface::Workspace::Methods::Events: event subscriptions
//!
//! ## Contract
//!
//! - Declares `Document`, `Folder`, `Notebook` and `Subscribe`.
//! - `MUST NOT` define a method in this file; each child category owns them.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Document;

pub mod Folder;

pub mod Notebook;

pub mod Subscribe;
