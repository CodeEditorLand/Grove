//! # VSCode::WorkspaceSurface::Workspace::Support: shared codecs
//!
//! ## Contract
//!
//! - Declares `Encoding`: the local encode/decode helpers.
//! - `MUST NOT` define a function in this file; the child owns them.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns its codecs.

pub mod Encoding;
