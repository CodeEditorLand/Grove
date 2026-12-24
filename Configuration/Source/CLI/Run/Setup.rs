//! # CLI::Run::Setup: logging and argument parsing helpers
//!
//! ## Contract
//!
//! - Declares `InitLogging` and `Parse_PreopenedDir`.
//! - `MUST NOT` define a function in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helper.

pub mod InitLogging;

pub mod Parse_PreopenedDir;
