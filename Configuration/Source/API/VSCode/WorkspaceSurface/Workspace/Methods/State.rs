//! # VSCode::WorkspaceSurface::Workspace::Methods::State: folders, environment and registry
//!
//! ## Contract
//!
//! - Declares `Environment`, `Folders`, `Registration`, `Registry` and
//!   `Transport`.
//! - `MUST NOT` define a method in this file; each child category owns them.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Environment;

pub mod Folders;

pub mod Registration;

pub mod Registry;

pub mod Transport;
