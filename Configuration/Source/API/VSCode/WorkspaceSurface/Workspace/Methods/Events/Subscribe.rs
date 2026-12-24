//! # VSCode::WorkspaceSurface::Workspace::Methods::Events::Subscribe: subscription helpers
//!
//! ## Contract
//!
//! - Declares `Notify` and `Subscribe`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Notify;

pub mod Subscribe;
