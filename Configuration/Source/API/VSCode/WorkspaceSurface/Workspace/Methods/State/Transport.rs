//! # VSCode::WorkspaceSurface::Workspace::Methods::State::Transport: transport helper
//!
//! ## Contract
//!
//! - Declares `Request`: sends one request over the transport and parses its
//!   JSON reply.
//! - `MUST NOT` define a method in this file; the child owns it.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns its method.

pub mod Request;
