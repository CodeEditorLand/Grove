//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Registration: provider registration
//!
//! ## Contract
//!
//! - Declares `CreateFileSystemWatcher`, `RegisterFileSystemProvider`,
//!   `RegisterNotebookSerializer`, `RegisterTaskProvider`,
//!   `RegisterTextDocumentContentProvider`, `RegisterTimelineProvider` and
//!   `RegisterWorkspaceTimelineProvider`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod CreateFileSystemWatcher;

pub mod RegisterFileSystemProvider;

pub mod RegisterNotebookSerializer;

pub mod RegisterTaskProvider;

pub mod RegisterTextDocumentContentProvider;

pub mod RegisterTimelineProvider;

pub mod RegisterWorkspaceTimelineProvider;
