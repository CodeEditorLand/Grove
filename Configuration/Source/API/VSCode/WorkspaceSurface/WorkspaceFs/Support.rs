//! # VSCode::WorkspaceSurface::WorkspaceFs::Support: reply parsers
//!
//! ## Contract
//!
//! - Declares `ParseBytes` and `ParseFileStat`: parse the host's JSON replies.
//! - `MUST NOT` define a parser in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its parser.

pub mod ParseBytes;

pub mod ParseFileStat;
