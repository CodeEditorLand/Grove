//! # API::VSCode::WorkspaceSurface: the `vscode.workspace` surface and its siblings
//!
//! ## Contract
//!
//! - Declares the workspace-surface children: `Workspace`, `WorkspaceFS`,
//!   `WorkspaceConfiguration`, `TasksNamespace` and `NotebooksNamespace`.
//! - `MUST NOT` define a facade type in this file; each child owns its
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its surface
//!   contract and refusals.

pub mod NotebooksNamespace;

pub mod TasksNamespace;

pub mod Workspace;

pub mod WorkspaceConfiguration;

pub mod WorkspaceFS;
