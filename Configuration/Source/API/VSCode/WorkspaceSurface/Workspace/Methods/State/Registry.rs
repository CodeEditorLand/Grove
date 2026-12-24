//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Registry: configuration and count
//!
//! ## Contract
//!
//! - Declares `ActiveRegistrationCount` and `GetConfiguration`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod ActiveRegistrationCount;

pub mod GetConfiguration;
