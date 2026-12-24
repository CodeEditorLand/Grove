//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Transport: transport calls
//!
//! ## Contract
//!
//! - Declares `GetAsync`, `Refresh` and `Update`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod GetAsync;

pub mod Refresh;

pub mod Update;
