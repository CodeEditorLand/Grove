//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Accessors: cache accessors
//!
//! ## Contract
//!
//! - Declares `Full_Key`, `Get`, `Has`, `Invalidate`, `Prime` and `Snapshot`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Full_Key;

pub mod Get;

pub mod Has;

pub mod Invalidate;

pub mod Prime;

pub mod Snapshot;
