//! # VSCode::WorkspaceSurface::WorkspaceFS::Methods::Operations: filesystem operations
//!
//! ## Contract
//!
//! - Declares `Copy`, `CreateDirectory`, `Delete`, `ReadDirectory`, `ReadFile`,
//!   `Rename`, `Stat` and `WriteFile`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Copy;

pub mod CreateDirectory;

pub mod Delete;

pub mod ReadDirectory;

pub mod ReadFile;

pub mod Rename;

pub mod Stat;

pub mod WriteFile;
