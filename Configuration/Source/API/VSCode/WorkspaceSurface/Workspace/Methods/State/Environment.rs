//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Environment: workspace environment
//!
//! ## Contract
//!
//! - Declares `IsTrusted`, `Name`, `PrimeTrusted`, `RootPath` and
//!   `WorkspaceFile`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod IsTrusted;

pub mod Name;

pub mod PrimeTrusted;

pub mod RootPath;

pub mod WorkspaceFile;
