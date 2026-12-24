//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Encoding: encode/decode
//!
//! ## Contract
//!
//! - Declares `Decode` and `Encode`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Decode;

pub mod Encode;
